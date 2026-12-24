use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::auth::sha256_hex;
use crate::common::error::AppError;
use crate::common::i18n::{t, t_args, ts};
use crate::common::time::now_utc;
use crate::common::try_catch::try_service;
use crate::constants::events::{DEMO_RESET, PLATFORM_UPDATED};
use crate::constants::plans::PLAN_BASIC;
use crate::constants::roles::{ACTOR_SYSTEM, ROLE_PLATFORM_ADMIN};
use crate::models::store::StoreRow;
use crate::models::tenant::SampleMemberRow;
use crate::repositories::{
    platform_repository, pos_connector_repository, store_repository, tenant_repository,
};
use crate::seed::reset_demo_data;
use crate::services::tenant_service::dtos::tenant_dto::CreateTenantRequest;
use crate::state::AppState;

pub async fn health_check(state: &AppState) -> Result<Value, AppError> {
    try_service("workspace_service::health_check", async {
        let ok = tenant_repository::ping_db(&state.db).await?;
        Ok(json!({
            "status": "ok",
            "database": if ok { "connected" } else { "unknown" },
            "timestamp": now_utc()
        }))
    })
    .await
}

pub async fn workspace_bootstrap(state: &AppState) -> Result<Value, AppError> {
    try_service("workspace_service::workspace_bootstrap", async {
        let tenants = tenant_repository::list_active_tenants(&state.db).await?;
        let stores = store_repository::list_all_active_stores(&state.db).await?;
        let members = tenant_repository::list_sample_members(&state.db).await?;
        let anchor_tenant_id = platform_repository::fetch_first_any_tenant_id(&state.db)
            .await?
            .unwrap_or_else(Uuid::nil);

        let items: Vec<Value> = tenants
            .into_iter()
            .map(|t| {
                let t_stores: Vec<&StoreRow> =
                    stores.iter().filter(|s| s.tenant_id == t.id).collect();
                let t_members: Vec<&SampleMemberRow> =
                    members.iter().filter(|m| m.tenant_id == t.id).collect();
                json!({
                    "id": t.id,
                    "code": t.code,
                    "name": t.name,
                    "saas_plan": t.saas_plan,
                    "is_active": t.is_active,
                    "max_stores_override": t.max_stores_override,
                    "open_api_enabled": t.open_api_enabled,
                    "contract_note": t.contract_note,
                    "contact_email": t.contact_email,
                    "expires_at": t.expires_at,
                    "whitelabel_config": t.whitelabel_config,
                    "api_key_preview": t.api_key_preview,
                    "demo_api_key": if state.config.demo_mode { t.demo_api_key } else { None },
                    "stores": t_stores,
                    "sample_members": t_members,
                    "created_at": t.created_at
                })
            })
            .collect();

        Ok(json!({
            "demo_mode": state.config.demo_mode,
            "zalo_app_id": state.config.zalo_app_id,
            "zalo_redirect_uri": state.config.zalo_redirect_uri,
            "platform_anchor_tenant_id": anchor_tenant_id,
            "tenants": items
        }))
    })
    .await
}

pub async fn create_tenant(
    state: &AppState,
    payload: CreateTenantRequest,
) -> Result<(String, Value), AppError> {
    try_service("workspace_service::create_tenant", async {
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

        if payload.saas_plan != PLAN_BASIC {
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
            ACTOR_SYSTEM,
            "TENANT_CREATED",
            "TENANT",
            &payload.code,
            t("svc.tenant.audit_created"),
            None,
            Some(json!({ "code": payload.code, "saas_plan": payload.saas_plan })),
        )
        .await?;

        tx.commit().await?;

        state
            .realtime
            .publish(PLATFORM_UPDATED, None, None, json!({ "tenant_id": tenant_id }));

        let msg = t_args("svc.tenant.created_success", &[&payload.name]);
        let body = json!({
            "id": tenant_id,
            "code": payload.code,
            "name": payload.name,
            "saas_plan": payload.saas_plan,
            "whitelabel_config": whitelabel,
            "api_key": raw_api_key,
            "default_store_id": store_id
        });
        Ok((msg, body))
    })
    .await
}

pub async fn reset_demo(state: &AppState) -> Result<Value, AppError> {
    try_service("workspace_service::reset_demo", async {
        if !state.config.demo_mode {
            return Err(AppError::Forbidden(ts("svc.tenant.reset_demo_only")));
        }

        reset_demo_data(&state.db).await?;
        state
            .realtime
            .publish(DEMO_RESET, None, None, json!({ "reset": true }));

        Ok(json!({ "reset": true }))
    })
    .await
}
