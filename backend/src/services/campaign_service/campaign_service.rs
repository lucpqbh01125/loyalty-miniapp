use rust_decimal::Decimal;
use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t, ts};
use crate::common::try_catch::try_service;
use crate::models::campaign::CampaignView;
use crate::repositories::campaign_repository;
use crate::services::campaign_service::dtos::campaign_dto::UpsertCampaignRequest;
use crate::state::AppState;

pub async fn list_portal_campaigns(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<CampaignView>, AppError> {
    try_service("campaign_service::list_portal_campaigns", async {
        campaign_repository::list_campaigns(&state.db, tenant_id).await
    })
    .await
}

pub async fn create_portal_campaign(
    state: &AppState,
    tenant_id: Uuid,
    payload: UpsertCampaignRequest,
) -> Result<CampaignView, AppError> {
    try_service("campaign_service::create_portal_campaign", async {
        let ctype = payload.campaign_type.trim().to_uppercase();
        if !matches!(
            ctype.as_str(),
            "WELCOME_BONUS" | "POINT_MULTIPLIER" | "TARGETED_VOUCHER"
        ) {
            return Err(AppError::Validation(ts("val.campaign.type_invalid")));
        }
        campaign_repository::insert_campaign(
            &state.db,
            tenant_id,
            &payload.code.trim().to_uppercase(),
            payload.name.trim(),
            &payload.description.unwrap_or_default(),
            &ctype,
            payload.multiplier.unwrap_or(Decimal::ONE),
            payload.bonus_points.unwrap_or(0),
            payload.is_active.unwrap_or(true),
        )
        .await
    })
    .await
}

pub async fn update_portal_campaign(
    state: &AppState,
    tenant_id: Uuid,
    campaign_id: Uuid,
    payload: UpsertCampaignRequest,
) -> Result<CampaignView, AppError> {
    try_service("campaign_service::update_portal_campaign", async {
        campaign_repository::update_campaign(
            &state.db,
            tenant_id,
            campaign_id,
            payload.name.trim(),
            &payload.description.unwrap_or_default(),
            &payload.campaign_type.trim().to_uppercase(),
            payload.multiplier.unwrap_or(Decimal::ONE),
            payload.bonus_points.unwrap_or(0),
            payload.is_active.unwrap_or(true),
        )
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.campaign.not_found")))
    })
    .await
}

pub async fn toggle_portal_campaign(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    campaign_id: Uuid,
) -> Result<CampaignView, AppError> {
    try_service("campaign_service::toggle_portal_campaign", async {
        let tx = state.db.begin().await?;
        let updated = campaign_repository::toggle_campaign(&tx, tenant_id, campaign_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.campaign.not_found")))?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "CAMPAIGN_TOGGLED",
            "CAMPAIGN",
            &updated.code,
            if updated.is_active {
                t("svc.campaign.audit_enabled")
            } else {
                t("svc.campaign.audit_paused")
            },
            None,
            Some(json!({ "is_active": updated.is_active })),
        )
        .await?;

        tx.commit().await?;
        Ok(updated)
    })
    .await
}
