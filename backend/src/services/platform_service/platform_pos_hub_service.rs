use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::PLATFORM_UPDATED;
use crate::constants::roles::ROLE_PLATFORM_ADMIN;
use crate::repositories::{platform_repository, pos_connector_repository};
use crate::services::platform_service::dtos::platform_dto::{
    CreatePosConnectorRequest, PlatformConnectorQuery, UpdatePosConnectorRequest,
};
use crate::state::AppState;

pub async fn list_pos_connectors(
    state: &AppState,
    query: PlatformConnectorQuery,
) -> Result<Value, AppError> {
    try_service("platform_pos_hub_service::list_pos_connectors", async {
        let vendor_filter = query
            .vendor
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "ALL")
            .map(str::to_uppercase);
        let connectors = pos_connector_repository::list_connectors(
            &state.db,
            query.tenant_id,
            vendor_filter.as_deref(),
        )
        .await?;
        let vendors = platform_repository::fetch_pos_vendor_breakdown(&state.db).await?;
        Ok(json!({
            "connectors": connectors,
            "vendor_breakdown": vendors
        }))
    })
    .await
}

pub async fn create_pos_connector(
    state: &AppState,
    actor_id: &str,
    payload: CreatePosConnectorRequest,
) -> Result<Value, AppError> {
    try_service("platform_pos_hub_service::create_pos_connector", async {
        let tx = state.db.begin().await?;
        let tenant = platform_repository::lock_tenant_by_id(&tx, payload.tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;

        let short_code: String = payload.vendor.to_lowercase().chars().take(4).collect();
        let rand_tail = &Uuid::new_v4().to_string().replace('-', "")[..4];
        let secret_preview = format!("whsec_{short_code}_••••{rand_tail}");

        let created = pos_connector_repository::insert_connector(
            &tx,
            tenant.id,
            &payload.connector_code,
            &payload.vendor,
            &payload.display_name,
            payload.store_id,
            &secret_preview,
            payload.sync_bills,
            payload.sync_refunds,
            payload.sync_members,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant.id,
            ROLE_PLATFORM_ADMIN,
            actor_id,
            "POS_CONNECTOR_CREATED",
            "POS_CONNECTOR",
            &created.connector_code,
            &t_args(
                "svc.platform.audit_connector_created",
                &[&created.connector_code, &created.vendor],
            ),
            None,
            Some(json!({
                "vendor": created.vendor,
                "display_name": created.display_name
            })),
        )
        .await?;

        tx.commit().await?;

        state
            .realtime
            .publish(PLATFORM_UPDATED, None, None, json!({ "connector_id": created.id }));

        Ok(json!(created))
    })
    .await
}

pub async fn update_pos_connector(
    state: &AppState,
    actor_id: &str,
    connector_id: Uuid,
    payload: UpdatePosConnectorRequest,
) -> Result<Value, AppError> {
    try_service("platform_pos_hub_service::update_pos_connector", async {
        let tx = state.db.begin().await?;
        let updated = pos_connector_repository::update_connector(
            &tx,
            connector_id,
            &payload.display_name,
            payload.store_id,
            payload.sync_bills,
            payload.sync_refunds,
            payload.sync_members,
            payload.is_active,
        )
        .await?;

        write_audit_log(
            &tx,
            updated.tenant_id,
            ROLE_PLATFORM_ADMIN,
            actor_id,
            "POS_CONNECTOR_UPDATED",
            "POS_CONNECTOR",
            &updated.connector_code,
            &t_args(
                "svc.platform.audit_connector_updated",
                &[&updated.connector_code],
            ),
            None,
            Some(json!({
                "display_name": updated.display_name,
                "is_active": updated.is_active
            })),
        )
        .await?;

        tx.commit().await?;
        state
            .realtime
            .publish(PLATFORM_UPDATED, None, None, json!({ "connector_id": updated.id }));

        Ok(json!(updated))
    })
    .await
}

pub async fn toggle_pos_connector(
    state: &AppState,
    actor_id: &str,
    connector_id: Uuid,
) -> Result<(bool, Value), AppError> {
    try_service("platform_pos_hub_service::toggle_pos_connector", async {
        let tx = state.db.begin().await?;
        let updated = pos_connector_repository::toggle_connector(&tx, connector_id).await?;
        let state_label = if updated.is_active { "ACTIVE" } else { "PAUSED" };

        write_audit_log(
            &tx,
            updated.tenant_id,
            ROLE_PLATFORM_ADMIN,
            actor_id,
            "POS_CONNECTOR_TOGGLED",
            "POS_CONNECTOR",
            &updated.connector_code,
            &t_args(
                "svc.platform.audit_connector_toggled",
                &[&updated.connector_code, state_label],
            ),
            None,
            Some(json!({ "is_active": updated.is_active })),
        )
        .await?;

        tx.commit().await?;
        state
            .realtime
            .publish(PLATFORM_UPDATED, None, None, json!({ "connector_id": updated.id }));

        Ok((updated.is_active, json!(updated)))
    })
    .await
}
