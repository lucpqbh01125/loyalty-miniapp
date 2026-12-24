use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::{t, ts};
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::constants::headers::{IDEMPOTENCY_KEY, X_API_KEY};
use crate::services::workflow_service;
use crate::services::workflow_service::dtos::workflow_dto::{
    KillSwitchWorkflowRequest, OpenCustomEventRequest,
};
use crate::state::AppState;

pub async fn get_platform_workflows_health(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_workflow_controller::get_platform_workflows_health", async move {
        auth.require_platform_admin()?;
        let data = workflow_service::get_platform_workflows_health(&state).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn kill_switch_workflow(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(workflow_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<KillSwitchWorkflowRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_workflow_controller::kill_switch_workflow", async move {
        auth.require_platform_admin()?;
        let data = workflow_service::kill_switch_platform_workflow(&state, workflow_id, payload).await?;
        Ok(ApiResponse::success_with_message(t("ctrl.workflow.killed"), data))
    })
    .await
}

pub async fn ingest_open_event(
    State(state): State<AppState>,
    headers: HeaderMap,
    ValidatedJson(payload): ValidatedJson<OpenCustomEventRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_workflow_controller::ingest_open_event", async move {
        let api_key = headers
            .get(X_API_KEY)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized(ts("invalid_api_key")))?;
        let idem = headers.get(IDEMPOTENCY_KEY).and_then(|v| v.to_str().ok());
        let data = workflow_service::ingest_open_workflow_event(&state, api_key, idem, payload).await?;
        Ok(ApiResponse::success_with_message(t("ctrl.workflow.event_ingested"), data))
    })
    .await
}
