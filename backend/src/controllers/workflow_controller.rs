use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::{t, t_args};
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::workflow_service;
use crate::services::workflow_service::dtos::workflow_dto::{
    CreateWorkflowRequest, ExecutionsQuery, SaveWorkflowDraftRequest, SimulateWorkflowRequest,
    ToggleWorkflowStatusRequest, TriggerCohortRequest,
};
use crate::state::AppState;

pub async fn list_templates(
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::list_templates", async move {
        auth.require_admin()?;
        let data = workflow_service::list_templates().await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn list_workflows(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::list_workflows", async move {
        auth.require_admin()?;
        let rows = workflow_service::list_portal_workflows(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn get_workflow(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(workflow_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::get_workflow", async move {
        auth.require_admin()?;
        let detail = workflow_service::get_portal_workflow(&state, auth.tenant_id(), workflow_id).await?;
        Ok(ApiResponse::success(detail))
    })
    .await
}

pub async fn create_workflow(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateWorkflowRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::create_workflow", async move {
        auth.require_admin()?;
        let created = workflow_service::create_portal_workflow(&state, auth.tenant_id(), payload).await?;
        Ok(ApiResponse::created(t("ctrl.workflow.created"), created))
    })
    .await
}

pub async fn save_draft(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(workflow_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<SaveWorkflowDraftRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::save_draft", async move {
        auth.require_admin()?;
        let saved = workflow_service::save_portal_draft(&state, auth.tenant_id(), workflow_id, payload).await?;
        Ok(ApiResponse::success_with_message(t("ctrl.workflow.draft_saved"), saved))
    })
    .await
}

pub async fn validate_workflow(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(workflow_id): Path<Uuid>,
    body: Option<axum::Json<Value>>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::validate_workflow", async move {
        auth.require_admin()?;
        let def_override = body.and_then(|j| j.0.get("definition").cloned());
        let res = workflow_service::validate_portal_draft(&state, auth.tenant_id(), workflow_id, def_override).await?;
        Ok(ApiResponse::success(res))
    })
    .await
}

pub async fn simulate_workflow(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(workflow_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<SimulateWorkflowRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::simulate_workflow", async move {
        auth.require_admin()?;
        let res = workflow_service::simulate_portal_workflow(&state, auth.tenant_id(), workflow_id, payload).await?;
        Ok(ApiResponse::success(res))
    })
    .await
}

pub async fn publish_workflow(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(workflow_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::publish_workflow", async move {
        auth.require_admin()?;
        let (updated, ver) = workflow_service::publish_portal_workflow(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            workflow_id,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            t_args("ctrl.workflow.published", &[&ver.to_string()]),
            updated,
        ))
    })
    .await
}

pub async fn toggle_status(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(workflow_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<ToggleWorkflowStatusRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::toggle_status", async move {
        auth.require_admin()?;
        let updated = workflow_service::set_portal_workflow_status(
            &state,
            auth.tenant_id(),
            workflow_id,
            &payload.status,
        )
        .await?;
        Ok(ApiResponse::success_with_message(t("ctrl.workflow.status_updated"), updated))
    })
    .await
}

pub async fn rollback_version(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((workflow_id, version)): Path<(Uuid, i32)>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::rollback_version", async move {
        auth.require_admin()?;
        let updated = workflow_service::rollback_portal_workflow(
            &state,
            auth.tenant_id(),
            workflow_id,
            version,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            t_args("ctrl.workflow.rolled_back", &[&version.to_string()]),
            updated,
        ))
    })
    .await
}

pub async fn trigger_cohort(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(workflow_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<TriggerCohortRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::trigger_cohort", async move {
        auth.require_admin()?;
        let data = workflow_service::trigger_portal_cohort(&state, auth.tenant_id(), workflow_id, payload).await?;
        let count = data.get("triggered_count").and_then(Value::as_u64).unwrap_or(0);
        Ok(ApiResponse::success_with_message(
            t_args("ctrl.workflow.cohort_triggered", &[&count.to_string()]),
            data,
        ))
    })
    .await
}

pub async fn list_executions(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<ExecutionsQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::list_executions", async move {
        auth.require_admin()?;
        let rows = workflow_service::list_portal_executions(
            &state,
            auth.tenant_id(),
            query.workflow_id,
            query.status.as_deref(),
            query.limit.unwrap_or(50),
        )
        .await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn get_execution(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(exec_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::get_execution", async move {
        auth.require_admin()?;
        let row = workflow_service::get_portal_execution(&state, auth.tenant_id(), exec_id).await?;
        Ok(ApiResponse::success(row))
    })
    .await
}

pub async fn retry_execution(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(exec_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("workflow_controller::retry_execution", async move {
        auth.require_admin()?;
        let data = workflow_service::retry_portal_execution(&state, auth.tenant_id(), exec_id).await?;
        Ok(ApiResponse::success_with_message(t("ctrl.workflow.retried"), data))
    })
    .await
}
