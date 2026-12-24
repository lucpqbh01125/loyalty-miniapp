use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::domain::tier::compute_tier_progress;
use crate::models::member::MemberFullRow;
use crate::repositories::{loyalty_rule_repository, member_repository};
use crate::services::member_service::dtos::member_dto::{PortalMembersQuery, UpdateMemberRequest};
use crate::state::AppState;

pub async fn update_portal_member(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    member_id: Uuid,
    payload: UpdateMemberRequest,
) -> Result<MemberFullRow, AppError> {
    try_service("portal_member_service::update_portal_member", async {
        let phone_clean = payload
            .phone
            .as_deref()
            .map(|p| {
                p.chars()
                    .filter(|c| c.is_ascii_digit() || *c == '+')
                    .collect::<String>()
            })
            .filter(|s| !s.is_empty());

        let tx = state.db.begin().await?;
        let current = member_repository::lock_member_full_by_id(&tx, member_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.member.profile_not_found")))?;

        let next_tier = match payload.tier.as_deref() {
            Some(t) => {
                let up = t.trim().to_uppercase();
                if !matches!(up.as_str(), "STANDARD" | "GOLD" | "DIAMOND") {
                    return Err(AppError::Validation(ts("svc.member.tier_invalid")));
                }
                up
            }
            None => current.tier.clone(),
        };

        if let Some(ref ph) = phone_clean {
            if member_repository::find_duplicate_phone_excluding(&tx, tenant_id, ph, member_id)
                .await?
                .is_some()
            {
                return Err(AppError::Conflict(ts("svc.member.phone_exists_other")));
            }
        }

        let updated = member_repository::update_member_profile(
            &tx,
            member_id,
            tenant_id,
            &payload.full_name,
            phone_clean.as_deref(),
            &next_tier,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "MEMBER_UPDATED",
            "MEMBER",
            &updated.member_code,
            &t_args("svc.member.audit_updated", &[&updated.full_name]),
            Some(json!({ "full_name": current.full_name, "phone": current.phone, "tier": current.tier })),
            Some(json!({ "full_name": updated.full_name, "phone": updated.phone, "tier": updated.tier })),
        )
        .await?;

        tx.commit().await?;
        Ok(updated)
    })
    .await
}

pub async fn list_portal_members(
    state: &AppState,
    tenant_id: Uuid,
    query: PortalMembersQuery,
) -> Result<Vec<MemberFullRow>, AppError> {
    try_service("portal_member_service::list_portal_members", async {
        let search = query
            .q
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{}%", s.to_lowercase()));
        let tier = query
            .tier
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "ALL")
            .map(str::to_uppercase);

        member_repository::list_portal_members(
            &state.db,
            tenant_id,
            tier.as_deref(),
            search.as_deref(),
        )
        .await
    })
    .await
}

pub async fn get_portal_member_detail(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Value, AppError> {
    try_service("portal_member_service::get_portal_member_detail", async {
        let member = member_repository::find_member_full_by_id(&state.db, member_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.member.profile_not_found")))?;
        let rule = loyalty_rule_repository::load_active_rule(&state.db, tenant_id).await?;
        let tier_progress = compute_tier_progress(
            &member.tier,
            member.lifetime_points,
            &rule.to_tier_thresholds(),
        );

        let ledger =
            member_repository::list_member_recent_ledger(&state.db, tenant_id, member_id).await?;
        let redemptions =
            member_repository::list_member_recent_redemptions(&state.db, tenant_id, member_id)
                .await?;
        let bills =
            member_repository::list_member_recent_bills(&state.db, tenant_id, member_id).await?;

        Ok(json!({
            "member": member,
            "tier_progress": tier_progress,
            "ledger": ledger,
            "redemptions": redemptions,
            "bills": bills
        }))
    })
    .await
}
