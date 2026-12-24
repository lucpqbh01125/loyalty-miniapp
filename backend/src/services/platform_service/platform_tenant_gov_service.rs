use chrono::{Duration, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::auth::sha256_hex;
use crate::common::error::AppError;
use crate::common::i18n::{t, t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::{PLATFORM_UPDATED, WHITELABEL_UPDATED};
use crate::constants::roles::ROLE_PLATFORM_ADMIN;
use crate::repositories::platform_repository;
use crate::services::platform_service::dtos::platform_dto::{
    ToggleTenantStatusRequest, UpdateTenantGovernanceRequest,
};
use crate::state::AppState;

pub async fn update_tenant_governance(
    state: &AppState,
    actor_id: &str,
    tenant_id: Uuid,
    payload: UpdateTenantGovernanceRequest,
) -> Result<Value, AppError> {
    try_service("platform_tenant_gov_service::update_tenant_governance", async {
        let tx = state.db.begin().await?;
        let expires_at = payload
            .expires_days
            .filter(|d| *d > 0)
            .map(|days| Utc::now() + Duration::days(days));

        let updated = platform_repository::update_tenant_governance_tx(
            &tx,
            tenant_id,
            payload.name.as_deref(),
            &payload.saas_plan,
            payload.max_stores_override,
            payload.clear_max_stores_override,
            payload.open_api_enabled,
            &payload.contact_email,
            &payload.contract_note,
            expires_at,
            payload.clear_expires_at,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            ROLE_PLATFORM_ADMIN,
            actor_id,
            "TENANT_GOVERNANCE_UPDATED",
            "TENANT",
            &updated.code,
            &t_args("svc.platform.audit_governance", &[&updated.saas_plan]),
            None,
            Some(json!({
                "saas_plan": updated.saas_plan,
                "max_stores_override": updated.max_stores_override,
                "open_api_enabled": updated.open_api_enabled,
                "expires_at": updated.expires_at
            })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            WHITELABEL_UPDATED,
            Some(tenant_id),
            None,
            json!({
                "whitelabel_config": updated.whitelabel_config,
                "saas_plan": updated.saas_plan
            }),
        );
        state
            .realtime
            .publish(PLATFORM_UPDATED, None, None, json!({ "tenant_id": tenant_id }));

        Ok(json!(updated))
    })
    .await
}

pub async fn toggle_tenant_status(
    state: &AppState,
    actor_id: &str,
    tenant_id: Uuid,
    payload: ToggleTenantStatusRequest,
) -> Result<(String, Value), AppError> {
    try_service("platform_tenant_gov_service::toggle_tenant_status", async {
        let tx = state.db.begin().await?;
        let updated =
            platform_repository::set_tenant_active_tx(&tx, tenant_id, payload.is_active).await?;

        let audit_reason = if !payload.reason.is_empty() {
            payload.reason.clone()
        } else if updated.is_active {
            ts("svc.platform.audit_status_active")
        } else {
            ts("svc.platform.audit_status_suspended")
        };

        write_audit_log(
            &tx,
            tenant_id,
            ROLE_PLATFORM_ADMIN,
            actor_id,
            "TENANT_STATUS_TOGGLED",
            "TENANT",
            &updated.code,
            &audit_reason,
            None,
            Some(json!({ "is_active": updated.is_active })),
        )
        .await?;

        tx.commit().await?;

        state
            .realtime
            .publish(PLATFORM_UPDATED, None, None, json!({ "tenant_id": tenant_id }));

        let msg = if updated.is_active {
            t_args("ctrl.platform.tenant_activated", &[&updated.name])
        } else {
            t_args("ctrl.platform.tenant_suspended", &[&updated.name])
        };
        Ok((msg, json!(updated)))
    })
    .await
}

pub async fn rotate_tenant_api_key(
    state: &AppState,
    actor_id: &str,
    tenant_id: Uuid,
) -> Result<Value, AppError> {
    try_service("platform_tenant_gov_service::rotate_tenant_api_key", async {
        let tx = state.db.begin().await?;
        let existing = platform_repository::lock_tenant_by_id(&tx, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;

        let raw_api_key = format!(
            "{}_live_{}",
            existing.code.to_lowercase(),
            &Uuid::new_v4().to_string().replace('-', "")[..12]
        );
        let tail = &raw_api_key[raw_api_key.len().saturating_sub(4)..];
        let preview = format!("{}_live_••••{tail}", existing.code.to_lowercase());

        let updated = platform_repository::rotate_tenant_api_key_tx(
            &tx,
            tenant_id,
            &sha256_hex(&raw_api_key),
            &preview,
            &raw_api_key,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            ROLE_PLATFORM_ADMIN,
            actor_id,
            "TENANT_API_KEY_ROTATED",
            "TENANT",
            &updated.code,
            t("svc.platform.audit_api_key_rotated"),
            None,
            Some(json!({ "api_key_preview": preview })),
        )
        .await?;

        tx.commit().await?;

        state
            .realtime
            .publish(PLATFORM_UPDATED, None, None, json!({ "tenant_id": tenant_id }));

        Ok(json!({
            "tenant_id": tenant_id,
            "tenant_code": updated.code,
            "api_key": raw_api_key,
            "api_key_preview": updated.api_key_preview
        }))
    })
    .await
}
