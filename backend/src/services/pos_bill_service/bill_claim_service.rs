use chrono::{Duration, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::POINTS_EARNED;
use crate::constants::status::BILL_COMPLETED;
use crate::domain::ledger::ENTRY_EARN_BILL;
use crate::domain::rule_engine::calculate_points;
use crate::repositories::{loyalty_rule_repository, pos_bill_repository};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::state::AppState;

pub async fn claim_bill_for_member(
    state: &AppState,
    tenant_id: Uuid,
    raw_claim_code: &str,
    member_id: Uuid,
    actor_role: &str,
    actor_id: &str,
) -> Result<Value, AppError> {
    try_service("bill_claim_service::claim_bill_for_member", async {
        let raw = raw_claim_code.trim();
        if raw.is_empty() {
            return Err(AppError::Validation(ts("svc.bill.claim_code_required")));
        }
        let normalized = raw
            .split('|')
            .next_back()
            .map(str::trim)
            .unwrap_or(raw)
            .to_uppercase();

        let tx = state.db.begin().await?;
        let bill = pos_bill_repository::lock_bill_by_claim_code(&tx, tenant_id, &normalized)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.bill.claim_code_not_found")))?;

        if bill.status != BILL_COMPLETED {
            return Err(AppError::Conflict(ts("svc.bill.claim_already_refunded")));
        }
        if bill.member_id.is_some() || bill.claimed_at.is_some() {
            return Err(AppError::Conflict(ts("svc.bill.claim_already_claimed")));
        }
        let now = Utc::now();
        if let Some(exp) = bill.claim_expires_at {
            if exp < now {
                return Err(AppError::Conflict(ts("svc.bill.claim_expired")));
            }
        }

        let (member_tier, member_name, member_code) =
            pos_bill_repository::lock_unmerged_member_for_claim(&tx, member_id, tenant_id)
                .await?
                .ok_or_else(|| AppError::NotFound(ts("svc.member.profile_not_found")))?;

        let sku_bonus_pts = pos_bill_repository::sum_bill_sku_bonus_points(&tx, bill.id).await?;
        let rule = loyalty_rule_repository::load_active_rule(&tx, tenant_id).await?;
        let campaigns =
            loyalty_rule_repository::load_active_multiplier_campaigns(&tx, tenant_id).await?;
        let calc = calculate_points(
            bill.total_vnd,
            &member_tier,
            &rule.to_rule_config(),
            &campaigns,
        );
        let points_earned = calc.final_points + sku_bonus_pts;
        let mut trace_val = serde_json::to_value(&calc).unwrap_or_else(|_| json!({}));
        if let Some(obj) = trace_val.as_object_mut() {
            obj.insert("sku_bonus_points".to_string(), json!(sku_bonus_pts));
            obj.insert("total_with_sku_bonus".to_string(), json!(points_earned));
        }

        let ledger_reason = t_args(
            "svc.bill.claim_ledger_reason",
            &[&bill.bill_number, &normalized],
        );
        let ledger_res = append_ledger_and_update_member(
            &tx,
            LedgerAppendInput {
                tenant_id,
                member_id,
                entry_type: ENTRY_EARN_BILL,
                points_delta: points_earned,
                locked_delta: 0,
                lifetime_delta: points_earned,
                spent_delta_vnd: bill.total_vnd,
                ref_type: "POS_BILL_CLAIM",
                ref_id: &bill.bill_number,
                rule_version: Some(rule.version),
                calculation_trace: Some(trace_val),
                idempotency_key: Some(&format!("pos_bill_claim:{}", bill.id)),
                reason: &ledger_reason,
                actor_role,
                actor_id,
                expires_at: Some(now + Duration::days(i64::from(rule.point_expiry_days))),
            },
        )
        .await?;

        pos_bill_repository::mark_bill_claimed(&tx, bill.id, member_id, points_earned, now)
            .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "BILL_POINTS_CLAIMED",
            "POS_BILL",
            &bill.bill_number,
            &t_args(
                "svc.bill.claim_audit_reason",
                &[&normalized, &member_code, &points_earned.to_string()],
            ),
            Some(json!({ "member_id": null, "claim_code": normalized })),
            Some(json!({
                "member_id": member_id,
                "member_code": member_code,
                "points_earned": points_earned,
                "available_after": ledger_res.available_after
            })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            POINTS_EARNED,
            Some(tenant_id),
            Some(member_id),
            json!({
                "bill_id": bill.id,
                "bill_number": bill.bill_number,
                "claim_code": normalized,
                "total_vnd": bill.total_vnd,
                "points_delta": points_earned,
                "available_after": ledger_res.available_after,
                "tier_after": ledger_res.tier_after,
                "reason": t_args("svc.bill.claim_event_reason", &[&bill.bill_number])
            }),
        );

        Ok(json!({
            "bill_id": bill.id,
            "bill_number": bill.bill_number,
            "claim_code": normalized,
            "member_id": member_id,
            "member_name": member_name,
            "member_code": member_code,
            "points_earned": points_earned,
            "available_points": ledger_res.available_after,
            "tier": ledger_res.tier_after,
            "claimed_at": now
        }))
    })
    .await
}
