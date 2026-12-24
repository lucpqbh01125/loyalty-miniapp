use chrono::Utc;
use sea_orm::sea_query::{Expr, Func, LockBehavior, LockType};
use sea_orm::{
    ColumnTrait, ConnectionTrait, JoinType, QueryFilter, QueryOrder, QuerySelect, RelationTrait,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{Member, Redemption};
use crate::models::entities::{member, redemption, reward};
use crate::models::redemption::{
    ExpiredCandidate, LockedRedemptionRow, PendingRedemptionPosView, WalletItemView,
};
use crate::repositories::base_repository::BaseRepository;

pub async fn lock_member_tier_and_points<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<(String, i64)>, AppError> {
    let row = BaseRepository::<Member>::lock_by_id_scoped(db, tenant_id, member_id).await?;
    Ok(row.map(|m| (m.tier, m.available_points)))
}

pub async fn list_member_wallet<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<WalletItemView>, AppError> {
    let items = BaseRepository::<Redemption>::query_for_tenant(tenant_id)
        .filter(redemption::Column::MemberId.eq(member_id))
        .join(JoinType::InnerJoin, redemption::Relation::Reward.def())
        .select_only()
        .column(redemption::Column::Id)
        .column(redemption::Column::OneTimeCode)
        .column(redemption::Column::RewardId)
        .column_as(reward::Column::Name, "reward_name")
        .column(reward::Column::RewardType)
        .column(reward::Column::DiscountVnd)
        .column(redemption::Column::PointsLocked)
        .column(redemption::Column::Status)
        .column(redemption::Column::ExpiresAt)
        .column(redemption::Column::ConfirmedAt)
        .column(redemption::Column::CreatedAt)
        .order_by_desc(redemption::Column::CreatedAt)
        .limit(50)
        .into_model::<WalletItemView>()
        .all(db)
        .await?;
    Ok(items)
}

pub async fn lock_redemption_for_member<C: ConnectionTrait>(
    db: &C,
    redemption_id: Uuid,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Option<LockedRedemptionRow>, AppError> {
    let row = BaseRepository::<Redemption>::query_for_tenant(tenant_id)
        .filter(redemption::Column::Id.eq(redemption_id))
        .filter(redemption::Column::MemberId.eq(member_id))
        .lock_exclusive()
        .one(db)
        .await?;
    Ok(row.map(LockedRedemptionRow::from))
}

pub async fn lock_redemption_by_code<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code_upper: &str,
) -> Result<Option<LockedRedemptionRow>, AppError> {
    let row = BaseRepository::<Redemption>::query_for_tenant(tenant_id)
        .filter(Expr::expr(Func::upper(Expr::col(redemption::Column::OneTimeCode))).eq(code_upper))
        .lock_exclusive()
        .one(db)
        .await?;
    Ok(row.map(LockedRedemptionRow::from))
}

pub async fn fetch_member_full_name<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<String, AppError> {
    let row = BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, member_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
    Ok(row.full_name)
}

pub async fn list_pos_pending_redemptions<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<PendingRedemptionPosView>, AppError> {
    let rows = BaseRepository::<Redemption>::query_for_tenant(tenant_id)
        .filter(redemption::Column::Status.eq("RESERVED"))
        .filter(redemption::Column::ExpiresAt.gt(Utc::now()))
        .join(JoinType::InnerJoin, redemption::Relation::Member.def())
        .join(JoinType::InnerJoin, redemption::Relation::Reward.def())
        .select_only()
        .column(redemption::Column::Id)
        .column(redemption::Column::OneTimeCode)
        .column(redemption::Column::MemberId)
        .column(member::Column::MemberCode)
        .column_as(member::Column::FullName, "member_name")
        .column_as(member::Column::Tier, "member_tier")
        .column(redemption::Column::RewardId)
        .column_as(reward::Column::Name, "reward_name")
        .column(reward::Column::RewardType)
        .column(reward::Column::DiscountVnd)
        .column(redemption::Column::PointsLocked)
        .column(redemption::Column::Status)
        .column(redemption::Column::ExpiresAt)
        .column(redemption::Column::CreatedAt)
        .order_by_desc(redemption::Column::CreatedAt)
        .limit(30)
        .into_model::<PendingRedemptionPosView>()
        .all(db)
        .await?;
    Ok(rows)
}

pub async fn fetch_overdue_redemptions<C: ConnectionTrait>(
    db: &C,
) -> Result<Vec<ExpiredCandidate>, AppError> {
    let rows = BaseRepository::<Redemption>::query()
        .filter(redemption::Column::Status.eq("RESERVED"))
        .filter(redemption::Column::ExpiresAt.lt(Utc::now()))
        .lock_with_behavior(LockType::Update, LockBehavior::SkipLocked)
        .limit(50)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(ExpiredCandidate::from).collect())
}
