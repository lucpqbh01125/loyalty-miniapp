use chrono::{Duration, Utc};
use sea_orm::{DatabaseTransaction, TransactionTrait};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::{t, t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::{REDEMPTION_RELEASED, REDEMPTION_RESERVED};
use crate::domain::ledger::{ENTRY_REDEEM_LOCK, ENTRY_REDEEM_RELEASE};
use crate::domain::redemption::{
    generate_one_time_code, validate_cancel_transition, STATUS_CANCELLED, STATUS_RESERVED,
};
use crate::domain::tier::meets_min_tier;
use crate::models::redemption::WalletItemView;
use crate::repositories::{redemption_repository, reward_repository};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::reward_service::dtos::redemption_dto::ReservedRedemptionOutput;
use crate::services::workflow_service::dispatch_workflow_event;
use crate::state::AppState;

pub async fn reserve_redemption_tx(
    tx: &DatabaseTransaction,
    tenant_id: Uuid,
    member_id: Uuid,
    reward_id: Uuid,
    actor_role: &str,
    actor_id: &str,
) -> Result<ReservedRedemptionOutput, AppError> {
    try_service("redemption_reserve_service::reserve_redemption_tx", async {
        let (member_tier, available_points) =
            redemption_repository::lock_member_tier_and_points(tx, member_id, tenant_id)
                .await?
                .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;

        let reward = reward_repository::lock_reward_by_id(tx, reward_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_reward_not_found")))?;

        if !reward.is_active {
            return Err(AppError::Conflict(ts("svc.redemption.reward_paused")));
        }
        if !meets_min_tier(&member_tier, &reward.min_tier) {
            return Err(AppError::Forbidden(t_args(
                "svc.redemption.min_tier_required",
                &[&reward.min_tier],
            )));
        }
        if reward.stock_total - reward.stock_reserved <= 0 {
            return Err(AppError::Conflict(ts("svc.redemption.out_of_stock")));
        }
        if available_points < reward.points_cost {
            return Err(AppError::Conflict(t_args(
                "svc.redemption.insufficient_points",
                &[&reward.points_cost.to_string(), &available_points.to_string()],
            )));
        }

        let one_time_code = generate_one_time_code();
        let expires_at = Utc::now() + Duration::minutes(15);

        let redemption_id = redemption_repository::insert_redemption(
            tx,
            tenant_id,
            member_id,
            reward.id,
            &one_time_code,
            reward.points_cost,
            STATUS_RESERVED,
            expires_at,
        )
        .await?;

        reward_repository::increment_reward_reserved(tx, reward.id, tenant_id).await?;

        let ledger_reason = t_args("svc.redemption.reserve_ledger_reason", &[&reward.name]);
        let ledger_res = append_ledger_and_update_member(
            tx,
            LedgerAppendInput {
                tenant_id,
                member_id,
                entry_type: ENTRY_REDEEM_LOCK,
                points_delta: -reward.points_cost,
                locked_delta: reward.points_cost,
                lifetime_delta: 0,
                spent_delta_vnd: 0,
                ref_type: "REDEMPTION",
                ref_id: &one_time_code,
                rule_version: None,
                calculation_trace: Some(json!({ "reward_id": reward.id, "reward_name": reward.name })),
                idempotency_key: None,
                reason: &ledger_reason,
                actor_role,
                actor_id,
                expires_at: None,
            },
        )
        .await?;

        Ok(ReservedRedemptionOutput {
            redemption_id,
            one_time_code,
            reward_id: reward.id,
            reward_name: reward.name,
            reward_type: reward.reward_type,
            discount_vnd: reward.discount_vnd,
            points_locked: reward.points_cost,
            available_points_after: ledger_res.available_after,
            locked_points_after: ledger_res.locked_after,
            status: STATUS_RESERVED.to_string(),
            expires_at,
        })
    })
    .await
}

pub async fn reserve_app_redemption(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
    reward_id: Uuid,
    actor_role: &str,
    actor_id: &str,
) -> Result<ReservedRedemptionOutput, AppError> {
    try_service("redemption_reserve_service::reserve_app_redemption", async {
        let tx = state.db.begin().await?;
        let reserved = reserve_redemption_tx(
            &tx, tenant_id, member_id, reward_id, actor_role, actor_id,
        )
        .await?;
        tx.commit().await?;

        state.realtime.publish(
            REDEMPTION_RESERVED,
            Some(tenant_id),
            Some(member_id),
            json!({
                "redemption_id": reserved.redemption_id,
                "one_time_code": reserved.one_time_code,
                "reward_name": reserved.reward_name,
                "points_locked": reserved.points_locked,
                "available_after": reserved.available_points_after
            }),
        );

        let _ = dispatch_workflow_event(
            state,
            tenant_id,
            "trigger.redemption_created",
            &format!("rdm:{}", reserved.redemption_id),
            Some(member_id),
            json!({
                "redemption_id": reserved.redemption_id,
                "one_time_code": reserved.one_time_code,
                "points_locked": reserved.points_locked
            }),
        )
        .await;

        Ok(reserved)
    })
    .await
}

pub async fn get_app_wallet(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<WalletItemView>, AppError> {
    try_service("redemption_reserve_service::get_app_wallet", async {
        redemption_repository::list_member_wallet(&state.db, tenant_id, member_id).await
    })
    .await
}

pub async fn cancel_app_redemption(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    redemption_id: Uuid,
) -> Result<(i64, Value), AppError> {
    try_service("redemption_reserve_service::cancel_app_redemption", async {
        let tx = state.db.begin().await?;
        let row = redemption_repository::lock_redemption_for_member(
            &tx,
            redemption_id,
            tenant_id,
            member_id,
        )
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_redemption_not_found")))?;
        validate_cancel_transition(&row.status)?;

        redemption_repository::update_redemption_status(&tx, row.id, STATUS_CANCELLED).await?;
        reward_repository::decrement_reward_reserved(&tx, row.reward_id, tenant_id).await?;

        let ledger_res = append_ledger_and_update_member(
            &tx,
            LedgerAppendInput {
                tenant_id,
                member_id,
                entry_type: ENTRY_REDEEM_RELEASE,
                points_delta: row.points_locked,
                locked_delta: -row.points_locked,
                lifetime_delta: 0,
                spent_delta_vnd: 0,
                ref_type: "REDEMPTION",
                ref_id: &row.one_time_code,
                rule_version: None,
                calculation_trace: Some(json!({ "cancelled": true })),
                idempotency_key: None,
                reason: t("svc.redemption.cancel_ledger_reason"),
                actor_role,
                actor_id,
                expires_at: None,
            },
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            REDEMPTION_RELEASED,
            Some(tenant_id),
            Some(member_id),
            json!({
                "redemption_id": row.id,
                "one_time_code": row.one_time_code,
                "points_released": row.points_locked,
                "available_after": ledger_res.available_after
            }),
        );

        Ok((
            row.points_locked,
            json!({
                "redemption_id": row.id,
                "status": STATUS_CANCELLED,
                "available_points": ledger_res.available_after,
                "locked_points": ledger_res.locked_after
            }),
        ))
    })
    .await
}
