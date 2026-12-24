use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::domain::tier::compute_tier_progress;
use crate::repositories::{loyalty_rule_repository, member_repository, tenant_repository};
use crate::state::AppState;

pub async fn get_app_home(
    state: &AppState,
    tenant_id: Uuid,
    is_guest: bool,
    member_id: Option<Uuid>,
) -> Result<Value, AppError> {
    try_service("app_member_service::get_app_home", async {
        let tenant_meta = tenant_repository::fetch_tenant_meta(&state.db, tenant_id).await?;
        let rule = loyalty_rule_repository::load_active_rule(&state.db, tenant_id).await?;
        let featured_rewards =
            member_repository::list_featured_rewards(&state.db, tenant_id).await?;
        let active_campaigns =
            member_repository::list_active_campaigns(&state.db, tenant_id).await?;

        let Some(mid) = member_id.filter(|_| !is_guest) else {
            return Ok(json!({
                "is_guest": true,
                "needs_consent": true,
                "tenant": {
                    "id": tenant_id,
                    "code": tenant_meta.0,
                    "name": tenant_meta.1,
                    "whitelabel_config": tenant_meta.2
                },
                "member": null,
                "featured_rewards": featured_rewards,
                "active_campaigns": active_campaigns
            }));
        };

        let member = member_repository::find_member_full_by_id(&state.db, mid, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
        let expiring_soon =
            member_repository::sum_expiring_soon_points(&state.db, tenant_id, mid).await?;
        let active_wallet_count =
            member_repository::count_reserved_wallet(&state.db, tenant_id, mid).await?;

        let tier_progress = compute_tier_progress(
            &member.tier,
            member.lifetime_points,
            &rule.to_tier_thresholds(),
        );

        Ok(json!({
            "is_guest": false,
            "needs_consent": member.consent_accepted_at.is_none(),
            "tenant": {
                "id": tenant_id,
                "code": tenant_meta.0,
                "name": tenant_meta.1,
                "whitelabel_config": tenant_meta.2
            },
            "member": member,
            "tier_progress": tier_progress,
            "tier_multiplier": rule.to_rule_config().multiplier_for_tier(&tier_progress.current_tier),
            "expiring_soon_points": expiring_soon,
            "active_wallet_count": active_wallet_count,
            "featured_rewards": featured_rewards,
            "active_campaigns": active_campaigns
        }))
    })
    .await
}

pub async fn get_app_qr(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Value, AppError> {
    try_service("app_member_service::get_app_qr", async {
        let tenant_code = tenant_repository::fetch_tenant_code(&state.db, tenant_id).await?;
        let member = member_repository::find_member_full_by_id(&state.db, member_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
        let rule = loyalty_rule_repository::load_active_rule(&state.db, tenant_id).await?;

        let qr_payload = format!("PRIMERA|{tenant_code}|{}", member.member_code);

        Ok(json!({
            "qr_payload": qr_payload,
            "member_id": member.id,
            "member_code": member.member_code,
            "full_name": member.full_name,
            "phone": member.phone,
            "tier": member.tier,
            "tier_multiplier": rule.to_rule_config().multiplier_for_tier(&member.tier),
            "available_points": member.available_points
        }))
    })
    .await
}
