use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::models::mission::MissionRow;
use crate::repositories::mission_repository;
use crate::services::mission_service::dtos::mission_dto::UpsertMissionRequest;
use crate::state::AppState;

pub async fn list_portal_missions(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<MissionRow>, AppError> {
    try_service("portal_mission_service::list_portal_missions", async {
        mission_repository::list_portal_missions(&state.db, tenant_id).await
    })
    .await
}

pub async fn create_portal_mission(
    state: &AppState,
    tenant_id: Uuid,
    payload: UpsertMissionRequest,
) -> Result<MissionRow, AppError> {
    try_service("portal_mission_service::create_portal_mission", async {
        if payload.code.len() < 2 {
            return Err(AppError::Validation(ts("svc.mission.create_fields_required")));
        }
        mission_repository::insert_portal_mission(
            &state.db,
            tenant_id,
            &payload.code,
            &payload.name,
            payload.description.unwrap_or_default().trim(),
            &payload.mission_type,
            payload.reward_points,
            payload.max_claims_per_member.unwrap_or(1).max(1),
            payload.is_active.unwrap_or(true),
        )
        .await
    })
    .await
}

pub async fn update_portal_mission(
    state: &AppState,
    tenant_id: Uuid,
    mission_id: Uuid,
    payload: UpsertMissionRequest,
) -> Result<MissionRow, AppError> {
    try_service("portal_mission_service::update_portal_mission", async {
        mission_repository::update_portal_mission(
            &state.db,
            tenant_id,
            mission_id,
            &payload.name,
            payload.description.unwrap_or_default().trim(),
            &payload.mission_type,
            payload.reward_points,
            payload.max_claims_per_member.unwrap_or(1).max(1),
            payload.is_active.unwrap_or(true),
        )
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.mission.not_found")))
    })
    .await
}

pub async fn toggle_portal_mission(
    state: &AppState,
    tenant_id: Uuid,
    mission_id: Uuid,
) -> Result<MissionRow, AppError> {
    try_service("portal_mission_service::toggle_portal_mission", async {
        mission_repository::toggle_portal_mission(&state.db, tenant_id, mission_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.mission.not_found")))
    })
    .await
}
