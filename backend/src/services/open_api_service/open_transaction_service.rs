use chrono::{Duration, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::auth::sha256_hex;
use crate::common::error::AppError;
use crate::common::i18n::{t, t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::POINTS_EARNED;
use crate::domain::ledger::ENTRY_EARN_BILL;
use crate::domain::rule_engine::calculate_points;
use crate::repositories::{
    loyalty_rule_repository, open_api_repository, pos_connector_repository,
};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::open_api_service::dtos::open_api_dto::OpenTransactionRequest;
use crate::services::open_api_service::open_member_reward_service::resolve_member;
use crate::state::AppState;

pub enum OpenTransactionOutcome {
    Replayed { status_code: u16, body: Value },
    Created { points_earned: i64, body: Value },
}

pub async fn open_create_transaction(
    state: &AppState,
    tenant_id: Uuid,
    tenant_code: &str,
    idem_key: String,
    payload: OpenTransactionRequest,
) -> Result<OpenTransactionOutcome, AppError> {
    try_service("open_transaction_service::open_create_transaction", async {
        let req_hash = sha256_hex(&serde_json::to_string(&payload).unwrap_or_default());
        let tx = state.db.begin().await?;

        if let Some((saved_hash, saved_status, mut saved_body)) =
            open_api_repository::lock_idempotency_record(&tx, tenant_id, &idem_key).await?
        {
            if saved_hash != req_hash {
                return Err(AppError::Conflict(ts("svc.open_api.idem_tx_mismatch")));
            }
            if let Some(obj) = saved_body.as_object_mut() {
                obj.insert("idempotent_replay".to_string(), Value::Bool(true));
            }
            tx.commit().await?;
            return Ok(OpenTransactionOutcome::Replayed {
                status_code: saved_status as u16,
                body: saved_body,
            });
        }

        let mut auto_enrolled = false;
        let (member_id, member_code, member_name, member_tier, _, _) = match resolve_member(
            state,
            tenant_id,
            payload.member_code.as_deref(),
            payload.phone.as_deref(),
        )
        .await
        {
            Ok(found) => found,
            Err(AppError::NotFound(_)) if payload.auto_enroll => {
                let ph = payload
                    .phone
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| s.len() >= 8)
                    .ok_or_else(|| AppError::NotFound(ts("svc.open_api.member_not_found")))?;
                let name = payload
                    .customer_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| s.len() >= 2)
                    .unwrap_or_else(|| t("svc.webhook.default_pos_customer"));
                let prefix: String = tenant_code.chars().take(2).collect();
                let suffix = &Uuid::new_v4().to_string().replace('-', "")[..4].to_uppercase();
                let new_code = format!("MBR-{prefix}-POS{suffix}");
                let new_id = open_api_repository::insert_open_api_member(
                    &tx, tenant_id, &new_code, name, ph, None,
                )
                .await?;
                auto_enrolled = true;
                (new_id, new_code, name.to_string(), "STANDARD".to_string(), 0, 0)
            }
            Err(e) => return Err(e),
        };

        let rule = loyalty_rule_repository::load_active_rule(&tx, tenant_id).await?;
        let campaigns =
            loyalty_rule_repository::load_active_multiplier_campaigns(&tx, tenant_id).await?;
        let calc = calculate_points(
            payload.amount_vnd,
            &member_tier,
            &rule.to_rule_config(),
            &campaigns,
        );
        let calc_json = serde_json::to_value(&calc).ok();

        let resolved_ref_type = pos_connector_repository::resolve_and_record_connector_sync_tx(
            &tx,
            tenant_id,
            payload.connector_code.as_deref(),
            payload.pos_vendor.as_deref(),
        )
        .await?
        .unwrap_or_else(|| "EXTERNAL_POS".to_string());

        let ext_order_id = payload.external_order_id.trim();
        let ledger_reason = t_args("svc.open_api.earn_ledger_reason", &[ext_order_id]);
        let ledger_res = append_ledger_and_update_member(
            &tx,
            LedgerAppendInput {
                tenant_id,
                member_id,
                entry_type: ENTRY_EARN_BILL,
                points_delta: calc.final_points,
                locked_delta: 0,
                lifetime_delta: calc.final_points,
                spent_delta_vnd: payload.amount_vnd,
                ref_type: &resolved_ref_type,
                ref_id: ext_order_id,
                rule_version: Some(rule.version),
                calculation_trace: calc_json.clone(),
                idempotency_key: Some(&idem_key),
                reason: &ledger_reason,
                actor_role: "OPEN_API",
                actor_id: tenant_code,
                expires_at: Some(Utc::now() + Duration::days(i64::from(rule.point_expiry_days))),
            },
        )
        .await?;

        let response_data = json!({
            "idempotent_replay": false,
            "idempotency_key": idem_key,
            "ledger_id": ledger_res.ledger_id,
            "external_order_id": ext_order_id,
            "pos_source": resolved_ref_type,
            "pos_vendor": payload.pos_vendor,
            "connector_code": payload.connector_code,
            "member_id": member_id,
            "member_code": member_code,
            "member_name": member_name,
            "auto_enrolled": auto_enrolled,
            "amount_vnd": payload.amount_vnd,
            "points_earned": calc.final_points,
            "available_points_after": ledger_res.available_after,
            "tier_after": ledger_res.tier_after,
            "calculation_trace": calc_json
        });

        open_api_repository::insert_idempotency_record(
            &tx,
            tenant_id,
            &idem_key,
            "POST /api/open/v1/transactions",
            &req_hash,
            200,
            &response_data,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            "OPEN_API",
            tenant_code,
            "OPEN_API_TRANSACTION",
            "POINT_LEDGER",
            &ledger_res.ledger_id.to_string(),
            &t_args(
                "svc.open_api.earn_audit_reason",
                &[&calc.final_points.to_string(), &payload.external_order_id],
            ),
            None,
            Some(response_data.clone()),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            POINTS_EARNED,
            Some(tenant_id),
            Some(member_id),
            json!({
                "source": "OPEN_API",
                "external_order_id": payload.external_order_id,
                "points_delta": calc.final_points,
                "available_after": ledger_res.available_after
            }),
        );

        Ok(OpenTransactionOutcome::Created {
            points_earned: calc.final_points,
            body: response_data,
        })
    })
    .await
}
