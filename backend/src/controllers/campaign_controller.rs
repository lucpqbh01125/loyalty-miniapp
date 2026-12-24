use axum::extract::{Path, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::campaign_service;
use crate::services::campaign_service::dtos::campaign_dto::UpsertCampaignRequest;
use crate::state::AppState;

pub async fn get_portal_campaigns(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("campaign_controller::get_portal_campaigns", async move {
        auth.require_admin()?;
        let rows = campaign_service::list_portal_campaigns(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn create_portal_campaign(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<UpsertCampaignRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("campaign_controller::create_portal_campaign", async move {
        auth.require_admin()?;
        let created =
            campaign_service::create_portal_campaign(&state, auth.tenant_id(), payload).await?;
        Ok(ApiResponse::created(t("ctrl.campaign.created"), created))
    })
    .await
}

pub async fn update_portal_campaign(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(campaign_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpsertCampaignRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("campaign_controller::update_portal_campaign", async move {
        auth.require_admin()?;
        let updated = campaign_service::update_portal_campaign(
            &state,
            auth.tenant_id(),
            campaign_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.campaign.updated"),
            updated,
        ))
    })
    .await
}

pub async fn toggle_portal_campaign(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(campaign_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("campaign_controller::toggle_portal_campaign", async move {
        auth.require_admin()?;
        let updated = campaign_service::toggle_portal_campaign(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            campaign_id,
        )
        .await?;

        Ok(ApiResponse::success_with_message(
            if updated.is_active {
                t("ctrl.campaign.enabled")
            } else {
                t("ctrl.campaign.paused")
            },
            updated,
        ))
    })
    .await
}
