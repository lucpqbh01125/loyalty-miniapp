use axum::extract::{Path, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::staff_service;
use crate::services::staff_service::dtos::staff_dto::UpsertStaffRequest;
use crate::state::AppState;

pub async fn get_portal_staff(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("staff_controller::get_portal_staff", async move {
        auth.require_admin()?;
        let rows = staff_service::list_portal_staff(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn create_portal_staff(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<UpsertStaffRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("staff_controller::create_portal_staff", async move {
        auth.require_admin()?;
        let row = staff_service::create_portal_staff(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        Ok(ApiResponse::created(t("ctrl.staff.created"), row))
    })
    .await
}

pub async fn update_portal_staff(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(staff_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpsertStaffRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("staff_controller::update_portal_staff", async move {
        auth.require_admin()?;
        let row = staff_service::update_portal_staff(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            staff_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(t("ctrl.staff.updated"), row))
    })
    .await
}

pub async fn toggle_portal_staff(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(staff_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("staff_controller::toggle_portal_staff", async move {
        auth.require_admin()?;
        let (row, active) =
            staff_service::toggle_portal_staff(&state, auth.tenant_id(), staff_id).await?;
        Ok(ApiResponse::success_with_message(
            if active {
                t("ctrl.staff.enabled")
            } else {
                t("ctrl.staff.disabled")
            },
            row,
        ))
    })
    .await
}
