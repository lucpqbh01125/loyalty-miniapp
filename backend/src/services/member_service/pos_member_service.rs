use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::REDEMPTION_RESERVED;
use crate::domain::tier::{compute_tier_progress, meets_min_tier};
use crate::models::member::FeaturedRewardRow;
use crate::repositories::{loyalty_rule_repository, member_repository};
use crate::services::member_service::dtos::member_dto::{
    PosAssistReserveRequest, PosMemberLookupQuery,
};
use crate::services::reward_service::dtos::redemption_dto::ReservedRedemptionOutput;
use crate::services::reward_service::reserve_redemption_tx;
use crate::state::AppState;

pub async fn pos_lookup_member(
    state: &AppState,
    tenant_id: Uuid,
    query: PosMemberLookupQuery,
) -> Result<Value, AppError> {
    try_service("pos_member_service::pos_lookup_member", async {
        let raw = query.q.trim();
        if raw.is_empty() {
            return Err(AppError::Validation(ts("svc.member.lookup_query_required")));
        }

        let normalized = raw
            .split('|')
            .next_back()
            .map(str::trim)
            .unwrap_or(raw)
            .to_lowercase();

        let member = member_repository::lookup_pos_member(
            &state.db,
            tenant_id,
            &normalized,
            &format!("%{normalized}%"),
        )
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.member.not_found_in_brand")))?;

        let rule = loyalty_rule_repository::load_active_rule(&state.db, tenant_id).await?;
        let vouchers =
            member_repository::list_member_active_vouchers(&state.db, tenant_id, member.id).await?;

        let tier_progress = compute_tier_progress(
            &member.tier,
            member.lifetime_points,
            &rule.to_tier_thresholds(),
        );
        let rule_cfg = rule.to_rule_config();
        let tier_mult = rule_cfg.multiplier_for_tier(&member.tier);
        let campaigns =
            loyalty_rule_repository::load_active_multiplier_campaigns(&state.db, tenant_id).await?;
        let best_camp_mult = campaigns
            .iter()
            .map(|c| c.multiplier)
            .filter(|m| *m > Decimal::ONE)
            .max()
            .unwrap_or(Decimal::ONE);
        let effective_mult = (tier_mult * best_camp_mult)
            .to_f64()
            .unwrap_or(1.0)
            .max(0.1);
        let vnd_to_next_tier = if tier_progress.points_to_next_tier > 0 {
            let base_pts_needed =
                (tier_progress.points_to_next_tier as f64 / effective_mult).ceil() as i64;
            base_pts_needed.max(1) * rule.vnd_per_point
        } else {
            0
        };

        let all_active_rewards = member_repository::list_affordable_rewards(
            &state.db,
            tenant_id,
            member.available_points,
        )
        .await?;
        let affordable_rewards: Vec<FeaturedRewardRow> = all_active_rewards
            .into_iter()
            .filter(|r| meets_min_tier(&member.tier, &r.min_tier))
            .take(4)
            .collect();

        Ok(json!({
            "member": member,
            "tier_multiplier": tier_mult,
            "campaign_multiplier": best_camp_mult,
            "vnd_per_point": rule.vnd_per_point,
            "tier_progress": tier_progress,
            "vnd_to_next_tier": vnd_to_next_tier,
            "affordable_rewards": affordable_rewards,
            "available_vouchers": vouchers
        }))
    })
    .await
}

pub async fn pos_assist_reserve_reward(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    member_id: Uuid,
    payload: PosAssistReserveRequest,
) -> Result<ReservedRedemptionOutput, AppError> {
    try_service("pos_member_service::pos_assist_reserve_reward", async {
        let tx = state.db.begin().await?;
        let reserved = reserve_redemption_tx(
            &tx,
            tenant_id,
            member_id,
            payload.reward_id,
            actor_role,
            actor_id,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "POS_ASSISTED_RESERVE",
            "REDEMPTION",
            &reserved.one_time_code,
            &t_args("svc.member.pos_assist_audit", &[&reserved.reward_name]),
            None,
            Some(json!({
                "member_id": member_id,
                "reward_id": reserved.reward_id,
                "points_locked": reserved.points_locked
            })),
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

        Ok(reserved)
    })
    .await
}
