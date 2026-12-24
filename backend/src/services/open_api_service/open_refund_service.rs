use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::auth::sha256_hex;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::domain::ledger::{compute_refund_compensation, ENTRY_REFUND_COMPENSATE};
use crate::repositories::open_api_repository;
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::open_api_service::dtos::open_api_dto::OpenRefundRequest;
use crate::services::open_api_service::open_member_reward_service::resolve_member;
use crate::state::AppState;

pub async fn open_refund_transaction(
    state: &AppState,
    tenant_id: Uuid,
    tenant_code: &str,
    idem_key: String,
    payload: OpenRefundRequest,
) -> Result<(bool, Value), AppError> {
    try_service("open_refund_service::open_refund_transaction", async {
        let req_hash = sha256_hex(&serde_json::to_string(&payload).unwrap_or_default());
        let tx = state.db.begin().await?;

        if let Some((saved_hash, _saved_status, mut saved_body)) =
            open_api_repository::lock_idempotency_record(&tx, tenant_id, &idem_key).await?
        {
            if saved_hash != req_hash {
                return Err(AppError::Conflict(ts("svc.open_api.idem_refund_mismatch")));
            }
            if let Some(obj) = saved_body.as_object_mut() {
                obj.insert("idempotent_replay".to_string(), Value::Bool(true));
            }
            tx.commit().await?;
            return Ok((true, saved_body));
        }

        let (member_id, member_code, _, _, current_avail, _) = resolve_member(
            state,
            tenant_id,
            payload.member_code.as_deref(),
            payload.phone.as_deref(),
        )
        .await?;

        let (delta, shortfall) =
            compute_refund_compensation(payload.points_to_deduct, current_avail);
        let reason = payload.reason.unwrap_or_else(|| {
            t_args(
                "svc.open_api.refund_default_reason",
                &[&payload.external_order_id],
            )
        });

        let ledger_res = append_ledger_and_update_member(
            &tx,
            LedgerAppendInput {
                tenant_id,
                member_id,
                entry_type: ENTRY_REFUND_COMPENSATE,
                points_delta: delta,
                locked_delta: 0,
                lifetime_delta: delta,
                spent_delta_vnd: 0,
                ref_type: "EXTERNAL_REFUND",
                ref_id: payload.external_order_id.trim(),
                rule_version: None,
                calculation_trace: Some(json!({ "shortfall": shortfall })),
                idempotency_key: Some(&idem_key),
                reason: &reason,
                actor_role: "OPEN_API",
                actor_id: tenant_code,
                expires_at: None,
            },
        )
        .await?;

        let response_data = json!({
            "idempotent_replay": false,
            "ledger_id": ledger_res.ledger_id,
            "member_code": member_code,
            "points_delta": delta,
            "available_points_after": ledger_res.available_after
        });

        open_api_repository::insert_idempotency_record(
            &tx,
            tenant_id,
            &idem_key,
            "POST /api/open/v1/refund",
            &req_hash,
            200,
            &response_data,
        )
        .await?;

        tx.commit().await?;
        Ok((false, response_data))
    })
    .await
}
