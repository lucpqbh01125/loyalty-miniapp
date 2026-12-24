use axum::extract::{Path, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::{t, t_args};
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::reward_service;
use crate::services::reward_service::dtos::redemption_dto::{
    ConfirmRedemptionRequest, ReserveRedemptionRequest,
};
use crate::state::AppState;

pub async fn reserve_app_redemption(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<ReserveRedemptionRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("redemption_controller::reserve_app_redemption", async move {
        let member_id = auth.require_member_id()?;
        let reserved = reward_service::reserve_app_redemption(
            &state,
            auth.tenant_id(),
            member_id,
            payload.reward_id,
            auth.role(),
            &auth.claims.sub,
        )
        .await?;
        Ok(ApiResponse::created(t("ctrl.redemption.reserved"), reserved))
    })
    .await
}

pub async fn get_app_wallet(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("redemption_controller::get_app_wallet", async move {
        let member_id = auth.require_member_id()?;
        let items = reward_service::get_app_wallet(&state, auth.tenant_id(), member_id).await?;
        Ok(ApiResponse::success(items))
    })
    .await
}

pub async fn cancel_app_redemption(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(redemption_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("redemption_controller::cancel_app_redemption", async move {
        let member_id = auth.require_member_id()?;
        let (points_released, data) = reward_service::cancel_app_redemption(
            &state,
            auth.tenant_id(),
            member_id,
            auth.role(),
            &auth.claims.sub,
            redemption_id,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            t_args(
                "ctrl.redemption.cancelled",
                &[&points_released.to_string()],
            ),
            data,
        ))
    })
    .await
}

pub async fn get_pos_pending_redemptions(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller(
        "redemption_controller::get_pos_pending_redemptions",
        async move {
            auth.require_pos_or_admin()?;
            let rows =
                reward_service::get_pos_pending_redemptions(&state, auth.tenant_id()).await?;
            Ok(ApiResponse::success(rows))
        },
    )
    .await
}

pub async fn confirm_pos_redemption(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<ConfirmRedemptionRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("redemption_controller::confirm_pos_redemption", async move {
        auth.require_pos_or_admin()?;
        let confirmed = reward_service::confirm_pos_redemption(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            auth.role(),
            &auth.claims.sub,
            &payload.one_time_code,
        )
        .await?;
        let msg = t_args("ctrl.redemption.confirmed", &[&confirmed.reward_name]);
        Ok(ApiResponse::success_with_message(msg, confirmed))
    })
    .await
}
