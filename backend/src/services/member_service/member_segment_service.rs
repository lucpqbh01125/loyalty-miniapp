use chrono::{Duration, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::POINTS_EARNED;
use crate::domain::ledger::ENTRY_MANUAL_ADJUST;
use crate::domain::tier::compute_tier_progress;
use crate::models::member::MemberFullRow;
use crate::repositories::{loyalty_rule_repository, member_repository};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::member_service::dtos::member_dto::SegmentBonusRequest;
use crate::state::AppState;

pub async fn grant_portal_segment_bonus(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    payload: SegmentBonusRequest,
) -> Result<(String, Value), AppError> {
    try_service("member_segment_service::grant_portal_segment_bonus", async {
        let tx = state.db.begin().await?;
        let rule = loyalty_rule_repository::load_active_rule(&tx, tenant_id).await?;
        let thresholds = rule.to_tier_thresholds();

        let candidates =
            member_repository::list_active_members_for_segment(&tx, tenant_id).await?;
        let matched: Vec<&MemberFullRow> = candidates
            .iter()
            .filter(|m| match payload.segment.as_str() {
                "VIP" => m.tier == "GOLD" || m.tier == "DIAMOND",
                "NEAR_UPGRADE" => {
                    let prog = compute_tier_progress(&m.tier, m.lifetime_points, &thresholds);
                    prog.points_to_next_tier > 0 && prog.points_to_next_tier <= 350
                }
                "NO_CONSENT" => m.consent_accepted_at.is_none(),
                "NO_PURCHASE" => m.total_spent_vnd == 0,
                _ => true,
            })
            .collect();

        if matched.is_empty() {
            return Err(AppError::Conflict(ts("svc.member.segment_empty")));
        }

        let batch_ref = format!(
            "SEG-{}",
            Uuid::new_v4().to_string().replace('-', "")[..6].to_uppercase()
        );
        let expires_at = Some(Utc::now() + Duration::days(i64::from(rule.point_expiry_days)));

        for m in &matched {
            append_ledger_and_update_member(
                &tx,
                LedgerAppendInput {
                    tenant_id,
                    member_id: m.id,
                    entry_type: ENTRY_MANUAL_ADJUST,
                    points_delta: payload.bonus_points,
                    locked_delta: 0,
                    lifetime_delta: payload.bonus_points,
                    spent_delta_vnd: 0,
                    ref_type: "SEGMENT_BONUS",
                    ref_id: &batch_ref,
                    rule_version: Some(rule.version),
                    calculation_trace: Some(
                        json!({ "segment": payload.segment, "batch_ref": batch_ref }),
                    ),
                    idempotency_key: Some(&format!("seg:{batch_ref}:{}", m.id)),
                    reason: &payload.reason,
                    actor_role,
                    actor_id,
                    expires_at,
                },
            )
            .await?;
        }

        let affected_count = matched.len() as i64;
        let total_points_granted = affected_count * payload.bonus_points;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "SEGMENT_BONUS_GRANTED",
            "SEGMENT",
            &batch_ref,
            &payload.reason,
            None,
            Some(json!({
                "segment": payload.segment,
                "affected_count": affected_count,
                "bonus_points_each": payload.bonus_points,
                "total_points_granted": total_points_granted
            })),
        )
        .await?;

        tx.commit().await?;

        let count_str = affected_count.to_string();
        state.realtime.publish(
            POINTS_EARNED,
            Some(tenant_id),
            None,
            json!({
                "points_delta": payload.bonus_points,
                "ref_id": batch_ref,
                "reason": t_args(
                    "svc.member.segment_event_reason",
                    &[&payload.segment, &count_str, &payload.reason],
                )
            }),
        );

        let msg = t_args(
            "svc.member.segment_success",
            &[
                &payload.bonus_points.to_string(),
                &count_str,
                &payload.segment,
                &total_points_granted.to_string(),
            ],
        );
        Ok((
            msg,
            json!({
                "batch_ref": batch_ref,
                "segment": payload.segment,
                "affected_count": affected_count,
                "total_points_granted": total_points_granted
            }),
        ))
    })
    .await
}
