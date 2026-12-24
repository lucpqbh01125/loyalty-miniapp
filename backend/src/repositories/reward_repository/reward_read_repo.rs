use sea_orm::{ColumnTrait, ConnectionTrait, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{Member, Reward};
use crate::models::entities::reward;
use crate::models::reward::{LockedRewardRow, RewardView};
use crate::repositories::base_repository::BaseRepository;

pub async fn fetch_member_points_and_tier<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<(i64, String)>, AppError> {
    let row = BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, member_id).await?;
    Ok(row.map(|m| (m.available_points, m.tier)))
}

pub async fn list_active_rewards<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<RewardView>, AppError> {
    let rows = BaseRepository::<Reward>::query_for_tenant(tenant_id)
        .filter(reward::Column::IsActive.eq(true))
        .order_by_asc(reward::Column::PointsCost)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(RewardView::from).collect())
}

pub async fn list_all_portal_rewards<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<RewardView>, AppError> {
    let rows = BaseRepository::<Reward>::query_for_tenant(tenant_id)
        .order_by_desc(reward::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(RewardView::from).collect())
}

pub async fn lock_reward_by_id<C: ConnectionTrait>(
    db: &C,
    reward_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<LockedRewardRow>, AppError> {
    let row = BaseRepository::<Reward>::lock_by_id_scoped(db, tenant_id, reward_id).await?;
    Ok(row.map(LockedRewardRow::from))
}

pub async fn lock_reward_summary<C: ConnectionTrait>(
    db: &C,
    reward_id: Uuid,
    tenant_id: Uuid,
) -> Result<(String, String, i64), AppError> {
    let row = BaseRepository::<Reward>::lock_by_id_scoped(db, tenant_id, reward_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_reward_not_found")))?;
    Ok((row.name, row.reward_type, row.discount_vnd))
}
