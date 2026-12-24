use chrono::{Duration, Utc};
use sea_orm::{DatabaseTransaction, TransactionTrait};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::constants::events::POINTS_EARNED;
use crate::domain::ledger::{apply_ledger_delta, BalanceSnapshot, ENTRY_MANUAL_ADJUST};
use crate::domain::tier::evaluate_tier;
use crate::repositories::{loyalty_rule_repository, point_ledger_repository};
use crate::services::loyalty_service::dtos::ledger_dto::{
    LedgerAppendInput, LedgerAppendResult, ManualAdjustRequest,
};
use crate::state::AppState;

pub async fn append_ledger_and_update_member(
    tx: &DatabaseTransaction,
    input: LedgerAppendInput<'_>,
) -> Result<LedgerAppendResult, AppError> {
    try_service(
        "ledger_mutation_service::append_ledger_and_update_member",
        async {
            let member =
                point_ledger_repository::lock_member_balance(tx, input.member_id, input.tenant_id)
                    .await?
                    .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;

            let next_bal = apply_ledger_delta(
                BalanceSnapshot {
                    available_points: member.available_points,
                    locked_points: member.locked_points,
                },
                input.points_delta,
                input.locked_delta,
            )?;

            let next_lifetime = (member.lifetime_points + input.lifetime_delta).max(0);
            let next_spent = (member.total_spent_vnd + input.spent_delta_vnd).max(0);

            let rule = loyalty_rule_repository::load_active_rule(tx, input.tenant_id).await?;
            let next_tier = evaluate_tier(next_lifetime, &rule.to_tier_thresholds()).to_string();

            let ledger_id = point_ledger_repository::insert_ledger_entry(
                tx,
                input.tenant_id,
                input.member_id,
                input.entry_type,
                input.points_delta,
                input.locked_delta,
                next_bal.available_points,
                next_bal.locked_points,
                input.ref_type,
                input.ref_id,
                input.rule_version,
                input.calculation_trace,
                input.idempotency_key,
                input.reason,
                input.actor_role,
                input.actor_id,
                input.expires_at,
            )
            .await?;

            point_ledger_repository::update_member_balances(
                tx,
                input.member_id,
                input.tenant_id,
                next_bal.available_points,
                next_bal.locked_points,
                next_lifetime,
                next_spent,
                &next_tier,
            )
            .await?;

            Ok(LedgerAppendResult {
                ledger_id,
                available_after: next_bal.available_points,
                locked_after: next_bal.locked_points,
                tier_after: next_tier,
            })
        },
    )
    .await
}

pub async fn manual_adjust_points(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    payload: ManualAdjustRequest,
) -> Result<Value, AppError> {
    try_service("ledger_mutation_service::manual_adjust_points", async {
        let tx = state.db.begin().await?;
        let rule = loyalty_rule_repository::load_active_rule(&tx, tenant_id).await?;
        let ref_id = format!("ADJ-{}", Uuid::new_v4().to_string()[..8].to_uppercase());
        let expires_at = if payload.points_delta > 0 {
            Some(Utc::now() + Duration::days(i64::from(rule.point_expiry_days)))
        } else {
            None
        };

        let result = append_ledger_and_update_member(
            &tx,
            LedgerAppendInput {
                tenant_id,
                member_id: payload.member_id,
                entry_type: ENTRY_MANUAL_ADJUST,
                points_delta: payload.points_delta,
                locked_delta: 0,
                lifetime_delta: payload.points_delta.max(0),
                spent_delta_vnd: 0,
                ref_type: "MANUAL_ADJUST",
                ref_id: &ref_id,
                rule_version: Some(rule.version),
                calculation_trace: Some(json!({ "manual": true, "delta": payload.points_delta })),
                idempotency_key: None,
                reason: &payload.reason,
                actor_role,
                actor_id,
                expires_at,
            },
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "MANUAL_POINT_ADJUST",
            "MEMBER",
            &payload.member_id.to_string(),
            &payload.reason,
            None,
            Some(json!({
                "ref_id": ref_id,
                "points_delta": payload.points_delta,
                "available_after": result.available_after,
                "tier_after": result.tier_after
            })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            POINTS_EARNED,
            Some(tenant_id),
            Some(payload.member_id),
            json!({
                "points_delta": payload.points_delta,
                "available_after": result.available_after,
                "ref_id": ref_id,
                "reason": payload.reason
            }),
        );

        Ok(json!({
            "ledger_id": result.ledger_id,
            "ref_id": ref_id,
            "available_points": result.available_after,
            "locked_points": result.locked_after,
            "tier": result.tier_after
        }))
    })
    .await
}
