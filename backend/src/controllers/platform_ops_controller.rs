use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::platform_service;
use crate::services::platform_service::dtos::platform_dto::{
    CreatePosConnectorRequest, PlatformAuditQuery, PlatformConnectorQuery, SimulatePosOrderRequest,
    UpdatePosConnectorRequest,
};
use crate::state::AppState;

pub async fn list_pos_connectors(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<PlatformConnectorQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_ops_controller::list_pos_connectors", async move {
        auth.require_platform_admin()?;
        let data = platform_service::list_pos_connectors(&state, query).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn create_pos_connector(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreatePosConnectorRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_ops_controller::create_pos_connector", async move {
        auth.require_platform_admin()?;
        let data =
            platform_service::create_pos_connector(&state, &auth.claims.sub, payload).await?;
        Ok(ApiResponse::created(
            t("ctrl.platform.connector_created"),
            data,
        ))
    })
    .await
}

pub async fn update_pos_connector(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(connector_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpdatePosConnectorRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_ops_controller::update_pos_connector", async move {
        auth.require_platform_admin()?;
        let data = platform_service::update_pos_connector(
            &state,
            &auth.claims.sub,
            connector_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.platform.connector_updated"),
            data,
        ))
    })
    .await
}

pub async fn toggle_pos_connector(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(connector_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_ops_controller::toggle_pos_connector", async move {
        auth.require_platform_admin()?;
        let (is_active, data) =
            platform_service::toggle_pos_connector(&state, &auth.claims.sub, connector_id).await?;
        let msg = if is_active {
            t("ctrl.platform.connector_enabled")
        } else {
            t("ctrl.platform.connector_paused")
        };
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}

pub async fn simulate_pos_connector_order(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<SimulatePosOrderRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller(
        "platform_ops_controller::simulate_pos_connector_order",
        async move {
            auth.require_platform_admin()?;
            let (msg, data) =
                platform_service::simulate_pos_connector_order(&state, payload).await?;
            Ok(ApiResponse::success_with_message(msg, data))
        },
    )
    .await
}

pub async fn list_platform_audit_logs(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<PlatformAuditQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_ops_controller::list_platform_audit_logs", async move {
        auth.require_platform_admin()?;
        let data = platform_service::list_platform_audit_logs(&state, query).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn reconcile_global_ledgers(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_ops_controller::reconcile_global_ledgers", async move {
        auth.require_platform_admin()?;
        let data = platform_service::reconcile_global_ledgers(&state).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}
