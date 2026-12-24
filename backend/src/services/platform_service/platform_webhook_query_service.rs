use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::try_catch::try_service;
use crate::repositories::{pos_connector_repository, pos_webhook_repository};
use crate::services::platform_service::dtos::pos_webhook_dto::PlatformWebhookLogsQuery;
use crate::state::AppState;

pub async fn list_platform_webhook_logs(
    state: &AppState,
    query: PlatformWebhookLogsQuery,
) -> Result<Value, AppError> {
    try_service("platform_webhook_query_service::list_platform_webhook_logs", async {
        let vendor_filter = query
            .vendor
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "ALL")
            .map(str::to_uppercase);
        let limit = query.limit.unwrap_or(50).clamp(1, 200);
        let rows = pos_webhook_repository::list_webhook_logs(
            &state.db,
            query.tenant_id,
            vendor_filter.as_deref(),
            limit,
        )
        .await?;
        Ok(json!(rows))
    })
    .await
}

pub async fn list_portal_pos_hub(state: &AppState, tenant_id: Uuid) -> Result<Value, AppError> {
    try_service("platform_webhook_query_service::list_portal_pos_hub", async {
        let connectors =
            pos_connector_repository::list_connectors(&state.db, Some(tenant_id), None).await?;
        let webhook_logs =
            pos_webhook_repository::list_webhook_logs(&state.db, Some(tenant_id), None, 30).await?;
        Ok(json!({
            "connectors": connectors,
            "webhook_logs": webhook_logs
        }))
    })
    .await
}
