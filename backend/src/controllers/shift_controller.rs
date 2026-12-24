use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t_args;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::shift_service;
use crate::services::shift_service::dtos::shift_dto::{
    CloseShiftRequest, OpenShiftRequest, ShiftStoreQuery,
};
use crate::state::AppState;

pub async fn get_current_pos_shift(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<ShiftStoreQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("shift_controller::get_current_pos_shift", async move {
        auth.require_pos_or_admin()?;
        let data = shift_service::get_current_pos_shift(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            query,
        )
        .await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn open_pos_shift(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<OpenShiftRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("shift_controller::open_pos_shift", async move {
        auth.require_pos_or_admin()?;
        let created = shift_service::open_pos_shift(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        let msg = t_args("ctrl.shift.opened", &[&created.shift_code]);
        Ok(ApiResponse::created(msg, created))
    })
    .await
}

pub async fn close_pos_shift(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(shift_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<CloseShiftRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("shift_controller::close_pos_shift", async move {
        auth.require_pos_or_admin()?;
        let closed = shift_service::close_pos_shift(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            shift_id,
            payload,
        )
        .await?;
        let msg = t_args("ctrl.shift.closed", &[&closed.shift_code]);
        Ok(ApiResponse::success_with_message(msg, closed))
    })
    .await
}

pub async fn get_pos_shifts(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<ShiftStoreQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("shift_controller::get_pos_shifts", async move {
        auth.require_pos_or_admin()?;
        let rows = shift_service::list_pos_shifts(&state, auth.tenant_id(), query).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}
