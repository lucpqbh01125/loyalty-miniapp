use sea_orm::{ConnectionTrait, IntoActiveModel, Set};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{LoyaltyMission, MemberMissionClaim};
use crate::models::entities::{loyalty_mission, member_mission_claim};
use crate::models::mission::MissionRow;
use crate::repositories::base_repository::BaseRepository;

pub async fn insert_mission_claim<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
    mission_id: Uuid,
    claim_key: &str,
    points_awarded: i64,
) -> Result<(), AppError> {
    BaseRepository::<MemberMissionClaim>::create(
        db,
        member_mission_claim::ActiveModel {
            tenant_id: Set(tenant_id),
            member_id: Set(member_id),
            mission_id: Set(mission_id),
            claim_key: Set(claim_key.to_owned()),
            points_awarded: Set(points_awarded),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_portal_mission<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code: &str,
    name: &str,
    description: &str,
    mission_type: &str,
    reward_points: i64,
    max_claims_per_member: i32,
    is_active: bool,
) -> Result<MissionRow, AppError> {
    let created = BaseRepository::<LoyaltyMission>::create(
        db,
        loyalty_mission::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set(code.to_owned()),
            name: Set(name.to_owned()),
            description: Set(description.to_owned()),
            mission_type: Set(mission_type.to_owned()),
            reward_points: Set(reward_points),
            max_claims_per_member: Set(max_claims_per_member),
            is_active: Set(is_active),
            ..Default::default()
        },
    )
    .await?;
    Ok(MissionRow::from(created))
}

#[allow(clippy::too_many_arguments)]
pub async fn update_portal_mission<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    mission_id: Uuid,
    name: &str,
    description: &str,
    mission_type: &str,
    reward_points: i64,
    max_claims_per_member: i32,
    is_active: bool,
) -> Result<Option<MissionRow>, AppError> {
    let Some(existing) =
        BaseRepository::<LoyaltyMission>::find_by_id_scoped(db, tenant_id, mission_id).await?
    else {
        return Ok(None);
    };
    let mut active = existing.into_active_model();
    active.name = Set(name.to_owned());
    active.description = Set(description.to_owned());
    active.mission_type = Set(mission_type.to_owned());
    active.reward_points = Set(reward_points);
    active.max_claims_per_member = Set(max_claims_per_member);
    active.is_active = Set(is_active);
    let updated = BaseRepository::<LoyaltyMission>::update(db, active).await?;
    Ok(Some(MissionRow::from(updated)))
}

pub async fn toggle_portal_mission<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    mission_id: Uuid,
) -> Result<Option<MissionRow>, AppError> {
    let Some(existing) =
        BaseRepository::<LoyaltyMission>::find_by_id_scoped(db, tenant_id, mission_id).await?
    else {
        return Ok(None);
    };
    let next_active = !existing.is_active;
    let mut active = existing.into_active_model();
    active.is_active = Set(next_active);
    let updated = BaseRepository::<LoyaltyMission>::update(db, active).await?;
    Ok(Some(MissionRow::from(updated)))
}
