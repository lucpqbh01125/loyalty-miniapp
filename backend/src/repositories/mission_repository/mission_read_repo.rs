use sea_orm::sea_query::{Expr, Func};
use sea_orm::{
    ColumnTrait, ConnectionTrait, FromQueryResult, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{
    LoyaltyMission, Member, MemberMissionClaim, PosBill, Redemption,
};
use crate::models::entities::{
    loyalty_mission, member_mission_claim, pos_bill, redemption,
};
use crate::models::mission::MissionRow;
use crate::repositories::base_repository::BaseRepository;

#[derive(Debug, FromQueryResult)]
struct MissionClaimCountRow {
    mission_id: Uuid,
    claim_count: i64,
}

pub async fn fetch_member_mission_meta<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<(String, String, Option<String>, Option<Uuid>), AppError> {
    let row = BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, member_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
    Ok((
        row.member_code,
        row.full_name,
        row.phone,
        row.referred_by_member_id,
    ))
}

pub async fn find_member_code_by_id<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
) -> Result<Option<String>, AppError> {
    let row = BaseRepository::<Member>::find_by_id(db, member_id).await?;
    Ok(row.map(|m| m.member_code))
}

pub async fn count_completed_bills<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<i64, AppError> {
    let count = BaseRepository::<PosBill>::query_for_tenant(tenant_id)
        .filter(pos_bill::Column::MemberId.eq(member_id))
        .filter(pos_bill::Column::Status.eq("COMPLETED"))
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn count_member_redemptions<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<i64, AppError> {
    let count = BaseRepository::<Redemption>::query_for_tenant(tenant_id)
        .filter(redemption::Column::MemberId.eq(member_id))
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn list_active_missions<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<MissionRow>, AppError> {
    let rows = BaseRepository::<LoyaltyMission>::query_for_tenant(tenant_id)
        .filter(loyalty_mission::Column::IsActive.eq(true))
        .order_by_asc(loyalty_mission::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(MissionRow::from).collect())
}

pub async fn list_member_mission_claim_counts<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<(Uuid, i64)>, AppError> {
    let rows = BaseRepository::<MemberMissionClaim>::query_for_tenant(tenant_id)
        .filter(member_mission_claim::Column::MemberId.eq(member_id))
        .select_only()
        .column(member_mission_claim::Column::MissionId)
        .column_as(
            Expr::col(member_mission_claim::Column::Id).count(),
            "claim_count",
        )
        .group_by(member_mission_claim::Column::MissionId)
        .into_model::<MissionClaimCountRow>()
        .all(db)
        .await?;
    Ok(rows
        .into_iter()
        .map(|r| (r.mission_id, r.claim_count))
        .collect())
}

pub async fn find_active_mission_by_code<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code_upper: &str,
) -> Result<Option<MissionRow>, AppError> {
    let row = BaseRepository::<LoyaltyMission>::query_for_tenant(tenant_id)
        .filter(Expr::expr(Func::upper(Expr::col(loyalty_mission::Column::Code))).eq(code_upper))
        .filter(loyalty_mission::Column::IsActive.eq(true))
        .one(db)
        .await?;
    Ok(row.map(MissionRow::from))
}

pub async fn count_member_claims_for_mission<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
    mission_id: Uuid,
) -> Result<i64, AppError> {
    let count = BaseRepository::<MemberMissionClaim>::query_for_tenant(tenant_id)
        .filter(member_mission_claim::Column::MemberId.eq(member_id))
        .filter(member_mission_claim::Column::MissionId.eq(mission_id))
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn fetch_member_profile_fields<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
) -> Result<(String, Option<String>), AppError> {
    let row = BaseRepository::<Member>::find_by_id(db, member_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
    Ok((row.full_name, row.phone))
}

pub async fn list_portal_missions<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<MissionRow>, AppError> {
    let rows = BaseRepository::<LoyaltyMission>::query_for_tenant(tenant_id)
        .order_by_desc(loyalty_mission::Column::IsActive)
        .order_by_desc(loyalty_mission::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(MissionRow::from).collect())
}
