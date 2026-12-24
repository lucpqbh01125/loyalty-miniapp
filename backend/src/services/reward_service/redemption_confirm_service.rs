use chrono::Utc;
use sea_orm::{DatabaseTransaction, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::REDEMPTION_CONFIRMED;
use crate::domain::ledger::ENTRY_REDEEM_COMMIT;
use crate::domain::redemption::{validate_confirm_transition, STATUS_CONFIRMED, STATUS_RESERVED};
use crate::models::redemption::PendingRedemptionPosView;
use crate::repositories::{redemption_repository, reward_repository};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::reward_service::dtos::redemption_dto::ConfirmedRedemptionOutput;
use crate::services::workflow_service::dispatch_workflow_event;
use crate::state::AppState;

pub async fn get_pos_pending_redemptions(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<PendingRedemptionPosView>, AppError> {
    try_service("redemption_confirm_service::get_pos_pending_redemptions", async {
        redemption_repository::list_pos_pending_redemptions(&state.db, tenant_id).await
    })
    .await
}

pub async fn confirm_redemption_tx(
    tx: &DatabaseTransaction,
    tenant_id: Uuid,
    one_time_code: &str,
    store_id: Option<Uuid>,
    used_in_bill_id: Option<Uuid>,
    actor_role: &str,
    actor_id: &str,
) -> Result<ConfirmedRedemptionOutput, AppError> {
    try_service("redemption_confirm_service::confirm_redemption_tx", async {
        let code = one_time_code.trim().to_uppercase();
        if code.is_empty() {
            return Err(AppError::Validation(ts("val.redemption.code_required")));
        }

        let row = redemption_repository::lock_redemption_by_code(tx, tenant_id, &code)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.redemption.not_found_system")))?;

        let now = Utc::now();
        validate_confirm_transition(&row.status, row.expires_at, now)?;

        let (reward_name, reward_type, discount_vnd) =
            reward_repository::lock_reward_summary(tx, row.reward_id, tenant_id).await?;
        let member_name =
            redemption_repository::fetch_member_full_name(tx, row.member_id, tenant_id).await?;

        redemption_repository::mark_redemption_confirmed(
            tx,
            row.id,
            STATUS_CONFIRMED,
            now,
            store_id,
            used_in_bill_id,
        )
        .await?;

        reward_repository::commit_reward_stock(tx, row.reward_id, tenant_id).await?;

        let ledger_reason = t_args("svc.redemption.confirm_ledger_reason", &[&reward_name]);
        append_ledger_and_update_member(
            tx,
            LedgerAppendInput {
                tenant_id,
                member_id: row.member_id,
                entry_type: ENTRY_REDEEM_COMMIT,
                points_delta: 0,
                locked_delta: -row.points_locked,
                lifetime_delta: 0,
                spent_delta_vnd: 0,
                ref_type: "REDEMPTION",
                ref_id: &row.one_time_code,
                rule_version: None,
                calculation_trace: Some(
                    json!({ "reward_name": reward_name, "committed_points": row.points_locked }),
                ),
                idempotency_key: None,
                reason: &ledger_reason,
                actor_role,
                actor_id,
                expires_at: None,
            },
        )
        .await?;

        write_audit_log(
            tx,
            tenant_id,
            actor_role,
            actor_id,
            "REDEMPTION_CONFIRMED",
            "REDEMPTION",
            &row.id.to_string(),
            &t_args(
                "svc.redemption.confirm_audit_reason",
                &[&row.one_time_code, &reward_name],
            ),
            Some(json!({ "status": STATUS_RESERVED })),
            Some(json!({ "status": STATUS_CONFIRMED, "points_committed": row.points_locked })),
        )
        .await?;

        Ok(ConfirmedRedemptionOutput {
            redemption_id: row.id,
            one_time_code: row.one_time_code,
            member_id: row.member_id,
            member_name,
            reward_name,
            reward_type,
            discount_vnd,
            points_committed: row.points_locked,
            status: STATUS_CONFIRMED.to_string(),
            confirmed_at: now,
        })
    })
    .await
}

pub async fn confirm_pos_redemption(
    state: &AppState,
    tenant_id: Uuid,
    store_id: Option<Uuid>,
    actor_role: &str,
    actor_id: &str,
    one_time_code: &str,
) -> Result<ConfirmedRedemptionOutput, AppError> {
    try_service("redemption_confirm_service::confirm_pos_redemption", async {
        let tx = state.db.begin().await?;
        let confirmed = confirm_redemption_tx(
            &tx,
            tenant_id,
            one_time_code,
            store_id,
            None,
            actor_role,
            actor_id,
        )
        .await?;
        tx.commit().await?;

        state.realtime.publish(
            REDEMPTION_CONFIRMED,
            Some(tenant_id),
            Some(confirmed.member_id),
            json!({
                "redemption_id": confirmed.redemption_id,
                "one_time_code": confirmed.one_time_code,
                "reward_name": confirmed.reward_name,
                "points_committed": confirmed.points_committed
            }),
        );

        let _ = dispatch_workflow_event(
            state,
            tenant_id,
            "trigger.voucher_used",
            &format!("vch_used:{}", confirmed.redemption_id),
            Some(confirmed.member_id),
            json!({
                "redemption_id": confirmed.redemption_id,
                "one_time_code": confirmed.one_time_code,
                "discount_vnd": confirmed.discount_vnd
            }),
        )
        .await;

        Ok(confirmed)
    })
    .await
}
