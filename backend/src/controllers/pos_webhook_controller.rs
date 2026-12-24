use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use axum::Json;
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::constants::headers::X_API_KEY;
use crate::services::platform_service;
use crate::services::platform_service::dtos::pos_webhook_dto::{
    PlatformWebhookLogsQuery, SimulateNativeWebhookRequest, WebhookApiKeyQuery,
};
use crate::state::AppState;

pub async fn ingest_public_pos_webhook(
    State(state): State<AppState>,
    Path((vendor, connector_code)): Path<(String, String)>,
    Query(query): Query<WebhookApiKeyQuery>,
    headers: HeaderMap,
    Json(raw_payload): Json<Value>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("pos_webhook_controller::ingest_public_pos_webhook", async move {
        let api_key = headers
            .get(X_API_KEY)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .or_else(|| {
                query
                    .api_key
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
            })
            .ok_or_else(|| AppError::Unauthorized(ts("missing_api_key")))?;

        let (msg, data) = platform_service::ingest_public_pos_webhook(
            &state,
            vendor,
            connector_code,
            api_key,
            raw_payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}

pub async fn list_platform_webhook_logs(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<PlatformWebhookLogsQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("pos_webhook_controller::list_platform_webhook_logs", async move {
        auth.require_platform_admin()?;
        let data = platform_service::list_platform_webhook_logs(&state, query).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn simulate_native_pos_webhook(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(connector_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<SimulateNativeWebhookRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("pos_webhook_controller::simulate_native_pos_webhook", async move {
        auth.require_platform_admin()?;
        let (msg, data) =
            platform_service::simulate_native_pos_webhook(&state, connector_id, payload).await?;
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}

pub async fn list_portal_pos_hub(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("pos_webhook_controller::list_portal_pos_hub", async move {
        auth.require_admin()?;
        let data = platform_service::list_portal_pos_hub(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}
