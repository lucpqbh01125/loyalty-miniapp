use sea_orm::{DatabaseConnection, TransactionTrait};
use serde_json::json;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::realtime::RealtimeHub;
use crate::common::try_catch::try_service;
use crate::constants::events::REDEMPTION_RELEASED;
use crate::constants::roles::ACTOR_SYSTEM;
use crate::domain::ledger::ENTRY_REDEEM_RELEASE;
use crate::domain::redemption::STATUS_EXPIRED;
use crate::repositories::{redemption_repository, reward_repository};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;

pub async fn expire_overdue_redemptions(
    db: &DatabaseConnection,
    realtime: &RealtimeHub,
) -> Result<usize, AppError> {
    try_service(
        "redemption_expiry_service::expire_overdue_redemptions",
        async {
            let tx = db.begin().await?;
            let overdue = redemption_repository::fetch_overdue_redemptions(&tx).await?;
            if overdue.is_empty() {
                return Ok(0);
            }

            let count = overdue.len();
            for item in &overdue {
                redemption_repository::update_redemption_status(&tx, item.id, STATUS_EXPIRED)
                    .await?;
                reward_repository::decrement_reward_reserved(&tx, item.reward_id, item.tenant_id)
                    .await?;

                append_ledger_and_update_member(
                    &tx,
                    LedgerAppendInput {
                        tenant_id: item.tenant_id,
                        member_id: item.member_id,
                        entry_type: ENTRY_REDEEM_RELEASE,
                        points_delta: item.points_locked,
                        locked_delta: -item.points_locked,
                        lifetime_delta: 0,
                        spent_delta_vnd: 0,
                        ref_type: "REDEMPTION_EXPIRY",
                        ref_id: &item.one_time_code,
                        rule_version: None,
                        calculation_trace: Some(json!({ "expired": true })),
                        idempotency_key: None,
                        reason: t("svc.redemption.expiry_reason"),
                        actor_role: ACTOR_SYSTEM,
                        actor_id: "EXPIRY_WORKER",
                        expires_at: None,
                    },
                )
                .await?;
            }

            tx.commit().await?;

            for item in overdue {
                realtime.publish(
                    REDEMPTION_RELEASED,
                    Some(item.tenant_id),
                    Some(item.member_id),
                    json!({
                        "redemption_id": item.id,
                        "one_time_code": item.one_time_code,
                        "points_released": item.points_locked,
                        "reason": "expired"
                    }),
                );
            }

            Ok(count)
        },
    )
    .await
}
