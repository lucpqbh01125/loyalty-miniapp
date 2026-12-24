use chrono::{Duration, NaiveDate};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::time::current_vn_date;
use crate::common::try_catch::try_service;
use crate::constants::loyalty::{
    REFERRAL_INVITEE_POINTS, REFERRAL_INVITER_POINTS, REFERRAL_MAX_PER_INVITER,
};
use crate::repositories::{checkin_referral_repository, mission_repository};
use crate::services::mission_service::checkin_service::checkin_points_for_streak;
use crate::state::AppState;

pub async fn get_app_missions(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Value, AppError> {
    try_service("mission_list_service::get_app_missions", async {
        let today: NaiveDate = current_vn_date();
        let yesterday = today - Duration::days(1);

        let member_meta =
            mission_repository::fetch_member_mission_meta(&state.db, member_id, tenant_id).await?;
        let referred_by_code = if let Some(ref_id) = member_meta.3 {
            mission_repository::find_member_code_by_id(&state.db, ref_id).await?
        } else {
            None
        };

        let recent_checkins =
            checkin_referral_repository::list_recent_checkins(&state.db, tenant_id, member_id)
                .await?;
        let total_checkins =
            checkin_referral_repository::count_member_checkins(&state.db, tenant_id, member_id)
                .await?;

        let checked_in_today = recent_checkins.first().is_some_and(|r| r.0 == today);
        let current_streak = match recent_checkins.first() {
            Some((d, streak, _)) if *d == today || *d == yesterday => *streak,
            _ => 0,
        };
        let next_streak = if checked_in_today {
            current_streak
        } else {
            current_streak + 1
        };
        let next_reward_points = checkin_points_for_streak(next_streak);
        let recent_dates: Vec<String> = recent_checkins
            .iter()
            .take(7)
            .map(|(d, _, _)| d.format("%Y-%m-%d").to_string())
            .collect();

        let bills_count =
            mission_repository::count_completed_bills(&state.db, tenant_id, member_id).await?;
        let redemptions_count =
            mission_repository::count_member_redemptions(&state.db, tenant_id, member_id).await?;
        let referral_count =
            checkin_referral_repository::count_referrals_by_inviter(&state.db, tenant_id, member_id)
                .await?;

        let missions = mission_repository::list_active_missions(&state.db, tenant_id).await?;
        let claims =
            mission_repository::list_member_mission_claim_counts(&state.db, tenant_id, member_id)
                .await?;

        let profile_ready = member_meta.1.trim().len() >= 2
            && member_meta
                .2
                .as_deref()
                .map(str::trim)
                .is_some_and(|p| p.len() >= 8);

        let mission_items: Vec<Value> = missions
            .into_iter()
            .map(|m| {
                let claimed_count = claims
                    .iter()
                    .find(|(mid, _)| *mid == m.id)
                    .map(|(_, c)| *c)
                    .unwrap_or(0);
                let max_claims = i64::from(m.max_claims_per_member.max(1));

                let (progress, target, can_claim, is_completed) = match m.mission_type.as_str() {
                    "COMPLETE_PROFILE" => {
                        let done = claimed_count >= max_claims;
                        let p = if profile_ready { 1 } else { 0 };
                        (p, 1, profile_ready && !done, done)
                    }
                    "FIRST_POS_BILL" => {
                        let done = claimed_count >= max_claims;
                        let p = bills_count.min(1);
                        (p, 1, bills_count >= 1 && !done, done)
                    }
                    "FIRST_REWARD_REDEEM" => {
                        let done = claimed_count >= max_claims;
                        let p = redemptions_count.min(1);
                        (p, 1, redemptions_count >= 1 && !done, done)
                    }
                    "REFER_FRIEND" => {
                        let p = referral_count.min(max_claims);
                        (p, max_claims, false, referral_count >= max_claims)
                    }
                    "DAILY_CHECKIN" => {
                        let p = if checked_in_today { 1 } else { 0 };
                        (p, 1, !checked_in_today, checked_in_today)
                    }
                    _ => {
                        let done = claimed_count >= max_claims;
                        let p = claimed_count.min(max_claims);
                        (p, max_claims, !done, done)
                    }
                };

                json!({
                    "id": m.id,
                    "code": m.code,
                    "name": m.name,
                    "description": m.description,
                    "mission_type": m.mission_type,
                    "reward_points": m.reward_points,
                    "max_claims_per_member": m.max_claims_per_member,
                    "claimed_count": claimed_count,
                    "progress": progress,
                    "target": target,
                    "can_claim": can_claim,
                    "is_completed": is_completed
                })
            })
            .collect();

        Ok(json!({
            "checkin": {
                "checked_in_today": checked_in_today,
                "current_streak": current_streak,
                "next_reward_points": next_reward_points,
                "total_checkins": total_checkins,
                "recent_dates": recent_dates
            },
            "referral": {
                "my_code": member_meta.0,
                "referred_by_code": referred_by_code,
                "total_referrals": referral_count,
                "max_referrals": REFERRAL_MAX_PER_INVITER,
                "inviter_bonus": REFERRAL_INVITER_POINTS,
                "invitee_bonus": REFERRAL_INVITEE_POINTS
            },
            "missions": mission_items
        }))
    })
    .await
}
