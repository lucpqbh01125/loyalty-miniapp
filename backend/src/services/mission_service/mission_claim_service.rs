use chrono::{Duration, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::POINTS_EARNED;
use crate::domain::ledger::ENTRY_MISSION_REWARD;
use crate::repositories::{loyalty_rule_repository, mission_repository};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::state::AppState;

pub async fn claim_app_mission(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    mission_code: &str,
) -> Result<(String, Value), AppError> {
    try_service("mission_claim_service::claim_app_mission", async {
        let code_upper = mission_code.trim().to_uppercase();
        let tx = state.db.begin().await?;

        let mission = mission_repository::find_active_mission_by_code(&tx, tenant_id, &code_upper)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.mission.active_not_found")))?;

        let claimed_count = mission_repository::count_member_claims_for_mission(
            &tx, tenant_id, member_id, mission.id,
        )
        .await?;

        let max_claims = i64::from(mission.max_claims_per_member.max(1));
        if claimed_count >= max_claims {
            return Err(AppError::Conflict(ts("svc.mission.max_claimed")));
        }

        match mission.mission_type.as_str() {
            "COMPLETE_PROFILE" => {
                let (full_name, phone) =
                    mission_repository::fetch_member_profile_fields(&tx, member_id).await?;
                let valid = full_name.trim().len() >= 2
                    && phone
                        .as_deref()
                        .map(str::trim)
                        .is_some_and(|p| p.len() >= 8);
                if !valid {
                    return Err(AppError::Validation(ts("svc.mission.profile_incomplete")));
                }
            }
            "FIRST_POS_BILL" => {
                let count =
                    mission_repository::count_completed_bills(&tx, tenant_id, member_id).await?;
                if count == 0 {
                    return Err(AppError::Conflict(ts("svc.mission.need_first_order")));
                }
            }
            "FIRST_REWARD_REDEEM" => {
                let count =
                    mission_repository::count_member_redemptions(&tx, tenant_id, member_id)
                        .await?;
                if count == 0 {
                    return Err(AppError::Conflict(ts("svc.mission.need_first_redemption")));
                }
            }
            "REFER_FRIEND" => {
                return Err(AppError::Validation(ts("svc.mission.referral_auto_only")));
            }
            "DAILY_CHECKIN" => {
                return Err(AppError::Validation(ts("svc.mission.use_daily_checkin")));
            }
            _ => {}
        }

        let claim_seq = claimed_count + 1;
        let claim_key = format!("mission:{}:{}", mission.code, claim_seq);

        mission_repository::insert_mission_claim(
            &tx,
            tenant_id,
            member_id,
            mission.id,
            &claim_key,
            mission.reward_points,
        )
        .await?;

        let rule = loyalty_rule_repository::load_active_rule(&tx, tenant_id).await?;
        let ledger_reason = t_args("svc.mission.ledger_reason", &[&mission.name]);
        let ledger_res = append_ledger_and_update_member(
            &tx,
            LedgerAppendInput {
                tenant_id,
                member_id,
                entry_type: ENTRY_MISSION_REWARD,
                points_delta: mission.reward_points,
                locked_delta: 0,
                lifetime_delta: mission.reward_points,
                spent_delta_vnd: 0,
                ref_type: "MISSION",
                ref_id: &mission.code,
                rule_version: Some(rule.version),
                calculation_trace: Some(json!({
                    "mission_code": mission.code,
                    "mission_type": mission.mission_type,
                    "reward_points": mission.reward_points
                })),
                idempotency_key: Some(&format!("mission_claim:{member_id}:{claim_key}")),
                reason: &ledger_reason,
                actor_role,
                actor_id,
                expires_at: Some(Utc::now() + Duration::days(i64::from(rule.point_expiry_days))),
            },
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            POINTS_EARNED,
            Some(tenant_id),
            Some(member_id),
            json!({
                "points_delta": mission.reward_points,
                "available_after": ledger_res.available_after,
                "tier_after": ledger_res.tier_after,
                "reason": t_args("svc.mission.event_reason", &[&mission.name])
            }),
        );

        let msg = t_args(
            "svc.mission.claim_success",
            &[&mission.name, &mission.reward_points.to_string()],
        );
        let data = json!({
            "mission_code": mission.code,
            "points_awarded": mission.reward_points,
            "available_points": ledger_res.available_after,
            "tier": ledger_res.tier_after
        });
        Ok((msg, data))
    })
    .await
}
