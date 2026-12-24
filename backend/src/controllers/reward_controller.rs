use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use serde_json::json;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::reward_service;
use crate::services::reward_service::dtos::reward_dto::{AppRewardsQuery, UpsertRewardRequest};
use crate::state::AppState;

pub async fn get_app_rewards(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<AppRewardsQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("reward_controller::get_app_rewards", async move {
        auth.require_customer()?;
        let data = reward_service::get_app_rewards(
            &state,
            auth.tenant_id(),
            auth.claims.member_id,
            query,
        )
        .await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn get_portal_rewards(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("reward_controller::get_portal_rewards", async move {
        auth.require_admin()?;
        let rows = reward_service::list_portal_rewards(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn create_portal_reward(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<UpsertRewardRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("reward_controller::create_portal_reward", async move {
        auth.require_admin()?;
        let created =
            reward_service::create_portal_reward(&state, auth.tenant_id(), payload).await?;
        Ok(ApiResponse::created(t("ctrl.reward.created"), created))
    })
    .await
}

pub async fn update_portal_reward(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(reward_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpsertRewardRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("reward_controller::update_portal_reward", async move {
        auth.require_admin()?;
        let updated =
            reward_service::update_portal_reward(&state, auth.tenant_id(), reward_id, payload)
                .await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.reward.updated"),
            updated,
        ))
    })
    .await
}

pub async fn delete_portal_reward(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(reward_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("reward_controller::delete_portal_reward", async move {
        auth.require_admin()?;
        reward_service::delete_portal_reward(&state, auth.tenant_id(), reward_id).await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.reward.hidden"),
            json!({ "id": reward_id }),
        ))
    })
    .await
}
