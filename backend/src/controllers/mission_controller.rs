use axum::extract::{Path, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::mission_service;
use crate::services::mission_service::dtos::mission_dto::{
    ApplyReferralRequest, UpsertMissionRequest,
};
use crate::state::AppState;

pub async fn get_app_missions(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("mission_controller::get_app_missions", async move {
        let member_id = auth.require_member_id()?;
        let data = mission_service::get_app_missions(&state, auth.tenant_id(), member_id).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn check_in_daily(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("mission_controller::check_in_daily", async move {
        let member_id = auth.require_member_id()?;
        let (msg, data) = mission_service::check_in_daily(
            &state,
            auth.tenant_id(),
            member_id,
            auth.role(),
            &auth.claims.sub,
        )
        .await?;
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}

pub async fn claim_app_mission(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(mission_code): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("mission_controller::claim_app_mission", async move {
        let member_id = auth.require_member_id()?;
        let (msg, data) = mission_service::claim_app_mission(
            &state,
            auth.tenant_id(),
            member_id,
            auth.role(),
            &auth.claims.sub,
            &mission_code,
        )
        .await?;
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}

pub async fn apply_app_referral(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<ApplyReferralRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("mission_controller::apply_app_referral", async move {
        let invitee_id = auth.require_member_id()?;
        let (msg, data) = mission_service::apply_app_referral(
            &state,
            auth.tenant_id(),
            invitee_id,
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}

pub async fn get_portal_missions(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("mission_controller::get_portal_missions", async move {
        auth.require_admin()?;
        let rows = mission_service::list_portal_missions(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn create_portal_mission(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<UpsertMissionRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("mission_controller::create_portal_mission", async move {
        auth.require_admin()?;
        let created =
            mission_service::create_portal_mission(&state, auth.tenant_id(), payload).await?;
        Ok(ApiResponse::created(t("ctrl.mission.created"), created))
    })
    .await
}

pub async fn update_portal_mission(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(mission_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpsertMissionRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("mission_controller::update_portal_mission", async move {
        auth.require_admin()?;
        let updated =
            mission_service::update_portal_mission(&state, auth.tenant_id(), mission_id, payload)
                .await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.mission.updated"),
            updated,
        ))
    })
    .await
}

pub async fn toggle_portal_mission(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(mission_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("mission_controller::toggle_portal_mission", async move {
        auth.require_admin()?;
        let updated =
            mission_service::toggle_portal_mission(&state, auth.tenant_id(), mission_id).await?;
        Ok(ApiResponse::success_with_message(
            if updated.is_active {
                t("ctrl.mission.enabled")
            } else {
                t("ctrl.mission.paused")
            },
            updated,
        ))
    })
    .await
}
