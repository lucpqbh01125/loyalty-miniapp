use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::domain::ledger::ENTRY_MANUAL_ADJUST;
use crate::repositories::member_repository;
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::member_service::dtos::member_dto::MergeMembersRequest;
use crate::state::AppState;

pub async fn merge_portal_members(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    payload: MergeMembersRequest,
) -> Result<(String, Value), AppError> {
    try_service("member_merge_service::merge_portal_members", async {
        let tx = state.db.begin().await?;
        let source = member_repository::lock_unmerged_member_by_id(
            &tx,
            payload.source_member_id,
            tenant_id,
        )
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.member.merge_source_not_found")))?;

        if source.locked_points > 0 {
            return Err(AppError::Conflict(ts("svc.member.merge_source_locked")));
        }

        let transfer_points = source.available_points;
        let merge_ref = format!("MERGE-{}", Uuid::new_v4().to_string()[..8].to_uppercase());

        if transfer_points > 0 {
            let out_reason = t_args("svc.member.merge_out_reason", &[&payload.reason]);
            append_ledger_and_update_member(
                &tx,
                LedgerAppendInput {
                    tenant_id,
                    member_id: source.id,
                    entry_type: ENTRY_MANUAL_ADJUST,
                    points_delta: -transfer_points,
                    locked_delta: 0,
                    lifetime_delta: 0,
                    spent_delta_vnd: 0,
                    ref_type: "MEMBER_MERGE",
                    ref_id: &merge_ref,
                    rule_version: None,
                    calculation_trace: Some(json!({ "merged_into": payload.target_member_id })),
                    idempotency_key: None,
                    reason: &out_reason,
                    actor_role,
                    actor_id,
                    expires_at: None,
                },
            )
            .await?;

            let in_reason = t_args(
                "svc.member.merge_in_reason",
                &[&source.member_code, &payload.reason],
            );
            append_ledger_and_update_member(
                &tx,
                LedgerAppendInput {
                    tenant_id,
                    member_id: payload.target_member_id,
                    entry_type: ENTRY_MANUAL_ADJUST,
                    points_delta: transfer_points,
                    locked_delta: 0,
                    lifetime_delta: source.lifetime_points,
                    spent_delta_vnd: source.total_spent_vnd,
                    ref_type: "MEMBER_MERGE",
                    ref_id: &merge_ref,
                    rule_version: None,
                    calculation_trace: Some(json!({ "merged_from": source.id })),
                    idempotency_key: None,
                    reason: &in_reason,
                    actor_role,
                    actor_id,
                    expires_at: None,
                },
            )
            .await?;
        }

        member_repository::mark_member_merged(&tx, source.id, payload.target_member_id, tenant_id)
            .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "MEMBERS_MERGED",
            "MEMBER",
            &payload.target_member_id.to_string(),
            &payload.reason,
            Some(json!({ "source_member_id": source.id, "points": transfer_points })),
            Some(json!({ "target_member_id": payload.target_member_id, "merge_ref": merge_ref })),
        )
        .await?;

        tx.commit().await?;

        let msg = t_args(
            "svc.member.merge_success",
            &[&source.member_code, &transfer_points.to_string()],
        );
        Ok((
            msg,
            json!({
                "merge_ref": merge_ref,
                "transferred_points": transfer_points,
                "target_member_id": payload.target_member_id
            }),
        ))
    })
    .await
}
