use chrono::{Duration, NaiveDate, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::time::current_vn_date;
use crate::common::try_catch::try_service;
use crate::constants::events::POINTS_EARNED;
use crate::domain::ledger::ENTRY_MISSION_REWARD;
use crate::repositories::{checkin_referral_repository, loyalty_rule_repository};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::state::AppState;

pub(crate) fn checkin_points_for_streak(streak_days: i32) -> i64 {
    let base = 15_i64;
    let extra = i64::from((streak_days - 1).clamp(0, 5)) * 2;
    let weekly_bonus = if streak_days > 0 && streak_days % 7 == 0 {
        15
    } else {
        0
    };
    base + extra + weekly_bonus
}

pub async fn check_in_daily(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
    actor_role: &str,
    actor_id: &str,
) -> Result<(String, Value), AppError> {
    try_service("checkin_service::check_in_daily", async {
        let today: NaiveDate = current_vn_date();
        let yesterday = today - Duration::days(1);

        let tx = state.db.begin().await?;
        if checkin_referral_repository::find_checkin_on_date(&tx, tenant_id, member_id, today)
            .await?
            .is_some()
        {
            return Err(AppError::Conflict(ts("svc.checkin.already_done")));
        }

        let prev_streak =
            checkin_referral_repository::find_streak_on_date(&tx, tenant_id, member_id, yesterday)
                .await?;
        let streak_days = prev_streak.map(|s| s + 1).unwrap_or(1);
        let points_awarded = checkin_points_for_streak(streak_days);

        checkin_referral_repository::insert_checkin(
            &tx,
            tenant_id,
            member_id,
            today,
            streak_days,
            points_awarded,
        )
        .await?;

        let rule = loyalty_rule_repository::load_active_rule(&tx, tenant_id).await?;
        let date_key = today.format("%Y-%m-%d").to_string();
        let streak_str = streak_days.to_string();
        let ledger_reason = t_args("svc.checkin.ledger_reason", &[&streak_str]);
        let ledger_res = append_ledger_and_update_member(
            &tx,
            LedgerAppendInput {
                tenant_id,
                member_id,
                entry_type: ENTRY_MISSION_REWARD,
                points_delta: points_awarded,
                locked_delta: 0,
                lifetime_delta: points_awarded,
                spent_delta_vnd: 0,
                ref_type: "DAILY_CHECKIN",
                ref_id: &format!("CHK-{date_key}"),
                rule_version: Some(rule.version),
                calculation_trace: Some(json!({
                    "checkin_date": date_key,
                    "streak_days": streak_days,
                    "points_awarded": points_awarded
                })),
                idempotency_key: Some(&format!("checkin:{member_id}:{date_key}")),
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
                "points_delta": points_awarded,
                "available_after": ledger_res.available_after,
                "tier_after": ledger_res.tier_after,
                "reason": t_args("svc.checkin.event_reason", &[&streak_str])
            }),
        );

        let msg = t_args(
            "svc.checkin.success",
            &[&streak_str, &points_awarded.to_string()],
        );
        let data = json!({
            "checkin_date": date_key,
            "streak_days": streak_days,
            "points_awarded": points_awarded,
            "available_points": ledger_res.available_after,
            "tier": ledger_res.tier_after
        });
        Ok((msg, data))
    })
    .await
}
