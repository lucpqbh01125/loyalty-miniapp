use axum::extract::{Path, State};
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
    PlatformCreateTenantRequest, ToggleTenantStatusRequest, UpdateTenantGovernanceRequest,
};
use crate::state::AppState;

pub async fn get_platform_overview(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_tenant_controller::get_platform_overview", async move {
        auth.require_platform_admin()?;
        let data = platform_service::get_platform_overview(&state).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn list_platform_tenants(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_tenant_controller::list_platform_tenants", async move {
        auth.require_platform_admin()?;
        let data = platform_service::list_platform_tenants(&state).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn provision_platform_tenant(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<PlatformCreateTenantRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller(
        "platform_tenant_controller::provision_platform_tenant",
        async move {
            auth.require_platform_admin()?;
            let (msg, data) =
                platform_service::provision_platform_tenant(&state, &auth.claims.sub, payload)
                    .await?;
            Ok(ApiResponse::created(msg, data))
        },
    )
    .await
}

pub async fn update_tenant_governance(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(tenant_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpdateTenantGovernanceRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller(
        "platform_tenant_controller::update_tenant_governance",
        async move {
            auth.require_platform_admin()?;
            let data = platform_service::update_tenant_governance(
                &state,
                &auth.claims.sub,
                tenant_id,
                payload,
            )
            .await?;
            Ok(ApiResponse::success_with_message(
                t("ctrl.platform.governance_updated"),
                data,
            ))
        },
    )
    .await
}

pub async fn toggle_tenant_status(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(tenant_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<ToggleTenantStatusRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_tenant_controller::toggle_tenant_status", async move {
        auth.require_platform_admin()?;
        let (msg, data) = platform_service::toggle_tenant_status(
            &state,
            &auth.claims.sub,
            tenant_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}

pub async fn rotate_tenant_api_key(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(tenant_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("platform_tenant_controller::rotate_tenant_api_key", async move {
        auth.require_platform_admin()?;
        let data =
            platform_service::rotate_tenant_api_key(&state, &auth.claims.sub, tenant_id).await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.platform.api_key_rotated"),
            data,
        ))
    })
    .await
}
