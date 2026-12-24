use chrono::{Duration, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::auth::sha256_hex;
use crate::common::error::AppError;
use crate::common::i18n::{t, t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::PLATFORM_UPDATED;
use crate::constants::plans::PLAN_BASIC;
use crate::constants::roles::ROLE_PLATFORM_ADMIN;
use crate::repositories::{platform_repository, pos_connector_repository, tenant_repository};
use crate::services::platform_service::dtos::platform_dto::PlatformCreateTenantRequest;
use crate::state::AppState;

pub async fn list_platform_tenants(state: &AppState) -> Result<Value, AppError> {
    try_service("platform_tenant_service::list_platform_tenants", async {
        let tenants = platform_repository::list_all_tenants_summary(&state.db).await?;
        Ok(json!(tenants))
    })
    .await
}

pub async fn provision_platform_tenant(
    state: &AppState,
    actor_id: &str,
    payload: PlatformCreateTenantRequest,
) -> Result<(String, Value), AppError> {
    try_service("platform_tenant_service::provision_platform_tenant", async {
        let primary = payload
            .primary_color
            .unwrap_or_else(|| "#4F46E5".to_string());
        let gradient = format!("linear-gradient(135deg, {primary} 0%, #1E1B4B 100%)");
        let tagline = payload
            .tagline
            .unwrap_or_else(|| ts("svc.tenant.default_tagline"));
        let prefix: String = payload.code.chars().take(2).collect();
        let raw_api_key = format!(
            "{}_live_{}",
            payload.code.to_lowercase(),
            &Uuid::new_v4().to_string().replace('-', "")[..12]
        );
        let preview = format!("{}_live_••••", payload.code.to_lowercase());

        let whitelabel = json!({
            "brand_name": payload.name,
            "tagline": tagline,
            "primary_color": primary,
            "gradient": gradient,
            "soft_bg": "#EEF2FF",
            "logo_text": prefix,
            "home_blocks": [
                { "key": "hero_card", "label": t("svc.tenant.widget_hero_card"), "enabled": true, "order": 1 },
                { "key": "quick_actions", "label": t("svc.tenant.widget_quick_actions"), "enabled": true, "order": 2 },
                { "key": "featured_rewards", "label": t("svc.tenant.widget_featured_rewards"), "enabled": true, "order": 3 },
                { "key": "active_campaigns", "label": t("svc.tenant.widget_active_campaigns"), "enabled": true, "order": 4 }
            ]
        });

        let expires_at = payload
            .expires_days
            .filter(|d| *d > 0)
            .map(|days| Utc::now() + Duration::days(days));

        let tx = state.db.begin().await?;
        let (tenant_id, store_id) = tenant_repository::provision_tenant_tx(
            &tx,
            &payload.code,
            &payload.name,
            &payload.saas_plan,
            &prefix,
            &whitelabel,
            &sha256_hex(&raw_api_key),
            &preview,
            &raw_api_key,
        )
        .await?;

        tenant_repository::seed_default_missions(&tx, tenant_id).await?;

        platform_repository::update_tenant_governance_tx(
            &tx,
            tenant_id,
            None,
            &payload.saas_plan,
            payload.max_stores_override,
            false,
            payload.open_api_enabled,
            &payload.contact_email,
            &payload.contract_note,
            expires_at,
            false,
        )
        .await?;

        if payload.saas_plan != PLAN_BASIC && payload.open_api_enabled {
            pos_connector_repository::seed_default_connectors_tx(
                &tx,
                tenant_id,
                &payload.code,
                &payload.name,
                Some(store_id),
            )
            .await?;
        }

        write_audit_log(
            &tx,
            tenant_id,
            ROLE_PLATFORM_ADMIN,
            actor_id,
            "TENANT_CREATED",
            "TENANT",
            &payload.code,
            &t_args("svc.platform.audit_provisioned", &[&payload.saas_plan]),
            None,
            Some(json!({
                "code": payload.code,
                "saas_plan": payload.saas_plan,
                "open_api_enabled": payload.open_api_enabled,
                "max_stores_override": payload.max_stores_override
            })),
        )
        .await?;

        tx.commit().await?;

        state
            .realtime
            .publish(PLATFORM_UPDATED, None, None, json!({ "tenant_id": tenant_id }));

        let msg = t_args("ctrl.platform.tenant_provisioned", &[&payload.name]);
        Ok((
            msg,
            json!({
                "id": tenant_id,
                "code": payload.code,
                "name": payload.name,
                "saas_plan": payload.saas_plan,
                "api_key": raw_api_key,
                "api_key_preview": preview,
                "default_store_id": store_id
            }),
        ))
    })
    .await
}
