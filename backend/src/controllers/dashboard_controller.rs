use axum::extract::State;
use axum::response::IntoResponse;

use crate::common::error::AppError;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::services::dashboard_service;
use crate::state::AppState;

pub async fn get_portal_overview(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("dashboard_controller::get_portal_overview", async move {
        auth.require_admin()?;
        let data = dashboard_service::get_portal_overview(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}
