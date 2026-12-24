use chrono::{Duration, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::POINTS_EARNED;
use crate::constants::loyalty::{
    REFERRAL_INVITEE_POINTS, REFERRAL_INVITER_POINTS, REFERRAL_MAX_PER_INVITER,
};
use crate::constants::roles::ACTOR_SYSTEM;
use crate::domain::ledger::ENTRY_REFERRAL_BONUS;
use crate::repositories::{checkin_referral_repository, loyalty_rule_repository};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::mission_service::dtos::mission_dto::ApplyReferralRequest;
use crate::state::AppState;

pub async fn apply_app_referral(
    state: &AppState,
    tenant_id: Uuid,
    invitee_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    payload: ApplyReferralRequest,
) -> Result<(String, Value), AppError> {
    try_service("referral_service::apply_app_referral", async {
        let tx = state.db.begin().await?;
        let invitee =
            checkin_referral_repository::lock_invitee_for_referral(&tx, invitee_id, tenant_id)
                .await?;
        if invitee.2.is_some() {
            return Err(AppError::Conflict(ts("svc.referral.already_applied")));
        }

        let (inviter_id, inviter_code, inviter_name) =
            checkin_referral_repository::lock_inviter_by_code(
                &tx,
                tenant_id,
                &payload.referral_code,
            )
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.referral.inviter_not_found")))?;

        if inviter_id == invitee_id {
            return Err(AppError::Validation(ts("svc.referral.self_not_allowed")));
        }

        let inviter_ref_count =
            checkin_referral_repository::count_referrals_by_inviter(&tx, tenant_id, inviter_id)
                .await?;
        if inviter_ref_count >= REFERRAL_MAX_PER_INVITER {
            return Err(AppError::Conflict(ts("svc.referral.limit_reached")));
        }

        checkin_referral_repository::set_member_referred_by(&tx, invitee_id, inviter_id).await?;

        let rule = loyalty_rule_repository::load_active_rule(&tx, tenant_id).await?;
        let expiry = Some(Utc::now() + Duration::days(i64::from(rule.point_expiry_days)));

        let invitee_reason = t_args(
            "svc.referral.invitee_ledger_reason",
            &[&inviter_name, &inviter_code],
        );
        let invitee_res = append_ledger_and_update_member(
            &tx,
            LedgerAppendInput {
                tenant_id,
                member_id: invitee_id,
                entry_type: ENTRY_REFERRAL_BONUS,
                points_delta: REFERRAL_INVITEE_POINTS,
                locked_delta: 0,
                lifetime_delta: REFERRAL_INVITEE_POINTS,
                spent_delta_vnd: 0,
                ref_type: "REFERRAL_INVITEE",
                ref_id: &inviter_code,
                rule_version: Some(rule.version),
                calculation_trace: Some(json!({ "role": "invitee", "inviter_code": inviter_code })),
                idempotency_key: Some(&format!("referral:invitee:{invitee_id}")),
                reason: &invitee_reason,
                actor_role,
                actor_id,
                expires_at: expiry,
            },
        )
        .await?;

        let inviter_reason = t_args(
            "svc.referral.inviter_ledger_reason",
            &[&invitee.1, &invitee.0],
        );
        let inviter_res = append_ledger_and_update_member(
            &tx,
            LedgerAppendInput {
                tenant_id,
                member_id: inviter_id,
                entry_type: ENTRY_REFERRAL_BONUS,
                points_delta: REFERRAL_INVITER_POINTS,
                locked_delta: 0,
                lifetime_delta: REFERRAL_INVITER_POINTS,
                spent_delta_vnd: 0,
                ref_type: "REFERRAL_INVITER",
                ref_id: &invitee.0,
                rule_version: Some(rule.version),
                calculation_trace: Some(json!({ "role": "inviter", "invitee_code": invitee.0 })),
                idempotency_key: Some(&format!("referral:inviter:{inviter_id}:{invitee_id}")),
                reason: &inviter_reason,
                actor_role: ACTOR_SYSTEM,
                actor_id: &invitee.0,
                expires_at: expiry,
            },
        )
        .await?;

        let invitee_pts = REFERRAL_INVITEE_POINTS.to_string();
        let inviter_pts = REFERRAL_INVITER_POINTS.to_string();
        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "REFERRAL_APPLIED",
            "MEMBER",
            &invitee.0,
            &t_args(
                "svc.referral.audit_reason",
                &[&invitee.0, &inviter_code, &invitee_pts, &inviter_pts],
            ),
            None,
            Some(json!({
                "inviter_code": inviter_code,
                "invitee_code": invitee.0,
                "inviter_points": REFERRAL_INVITER_POINTS,
                "invitee_points": REFERRAL_INVITEE_POINTS
            })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            POINTS_EARNED,
            Some(tenant_id),
            Some(invitee_id),
            json!({
                "points_delta": REFERRAL_INVITEE_POINTS,
                "available_after": invitee_res.available_after,
                "tier_after": invitee_res.tier_after,
                "reason": t_args("svc.referral.event_reason", &[&inviter_code])
            }),
        );

        let msg = t_args(
            "svc.referral.apply_success",
            &[&inviter_code, &invitee_pts, &inviter_name, &inviter_pts],
        );
        let data = json!({
            "inviter_code": inviter_code,
            "inviter_name": inviter_name,
            "invitee_points": REFERRAL_INVITEE_POINTS,
            "inviter_points": REFERRAL_INVITER_POINTS,
            "available_points": invitee_res.available_after,
            "inviter_available_after": inviter_res.available_after
        });
        Ok((msg, data))
    })
    .await
}
