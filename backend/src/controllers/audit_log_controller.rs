use axum::extract::{Query, State};
use axum::response::IntoResponse;

use crate::common::error::AppError;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::services::audit_log_service;
use crate::services::audit_log_service::dtos::audit_log_dto::AuditLogQuery;
use crate::state::AppState;

pub async fn get_portal_audit_logs(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<AuditLogQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("audit_log_controller::get_portal_audit_logs", async move {
        auth.require_admin()?;
        let rows =
            audit_log_service::get_portal_audit_logs(&state, auth.tenant_id(), query).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}
