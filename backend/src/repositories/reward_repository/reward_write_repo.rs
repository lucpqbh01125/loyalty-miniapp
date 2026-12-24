use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, IntoActiveModel, QueryFilter, Set};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::Reward;
use crate::models::entities::reward;
use crate::models::reward::RewardView;
use crate::repositories::base_repository::BaseRepository;

pub async fn increment_reward_reserved<C: ConnectionTrait>(
    db: &C,
    reward_id: Uuid,
    tenant_id: Uuid,
) -> Result<(), AppError> {
    Reward::update_many()
        .col_expr(
            reward::Column::StockReserved,
            Expr::col(reward::Column::StockReserved).add(1),
        )
        .filter(reward::Column::Id.eq(reward_id))
        .filter(reward::Column::TenantId.eq(tenant_id))
        .exec(db)
        .await?;
    Ok(())
}

pub async fn decrement_reward_reserved<C: ConnectionTrait>(
    db: &C,
    reward_id: Uuid,
    tenant_id: Uuid,
) -> Result<(), AppError> {
    Reward::update_many()
        .col_expr(
            reward::Column::StockReserved,
            Expr::cust("GREATEST(stock_reserved - 1, 0)"),
        )
        .filter(reward::Column::Id.eq(reward_id))
        .filter(reward::Column::TenantId.eq(tenant_id))
        .exec(db)
        .await?;
    Ok(())
}

pub async fn commit_reward_stock<C: ConnectionTrait>(
    db: &C,
    reward_id: Uuid,
    tenant_id: Uuid,
) -> Result<(), AppError> {
    Reward::update_many()
        .col_expr(
            reward::Column::StockTotal,
            Expr::cust("GREATEST(stock_total - 1, 0)"),
        )
        .col_expr(
            reward::Column::StockReserved,
            Expr::cust("GREATEST(stock_reserved - 1, 0)"),
        )
        .filter(reward::Column::Id.eq(reward_id))
        .filter(reward::Column::TenantId.eq(tenant_id))
        .exec(db)
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_reward<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code: &str,
    name: &str,
    description: &str,
    reward_type: &str,
    discount_vnd: i64,
    points_cost: i64,
    min_tier: &str,
    stock_total: i32,
    is_active: bool,
) -> Result<RewardView, AppError> {
    let created = BaseRepository::<Reward>::create(
        db,
        reward::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set(code.to_owned()),
            name: Set(name.to_owned()),
            description: Set(description.to_owned()),
            reward_type: Set(reward_type.to_owned()),
            discount_vnd: Set(discount_vnd),
            points_cost: Set(points_cost),
            min_tier: Set(min_tier.to_owned()),
            stock_total: Set(stock_total),
            is_active: Set(is_active),
            ..Default::default()
        },
    )
    .await?;
    Ok(RewardView::from(created))
}

#[allow(clippy::too_many_arguments)]
pub async fn update_reward<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    reward_id: Uuid,
    name: &str,
    description: &str,
    reward_type: &str,
    discount_vnd: i64,
    points_cost: i64,
    min_tier: &str,
    stock_total: i32,
    is_active: bool,
) -> Result<Option<RewardView>, AppError> {
    let Some(existing) =
        BaseRepository::<Reward>::find_by_id_scoped(db, tenant_id, reward_id).await?
    else {
        return Ok(None);
    };
    let mut active = existing.into_active_model();
    active.name = Set(name.to_owned());
    active.description = Set(description.to_owned());
    active.reward_type = Set(reward_type.to_owned());
    active.discount_vnd = Set(discount_vnd);
    active.points_cost = Set(points_cost);
    active.min_tier = Set(min_tier.to_owned());
    active.stock_total = Set(stock_total);
    active.is_active = Set(is_active);
    let updated = BaseRepository::<Reward>::update(db, active).await?;
    Ok(Some(RewardView::from(updated)))
}

pub async fn soft_delete_reward<C: ConnectionTrait>(
    db: &C,
    reward_id: Uuid,
    tenant_id: Uuid,
) -> Result<u64, AppError> {
    let res = Reward::update_many()
        .col_expr(reward::Column::IsActive, Expr::value(false))
        .filter(reward::Column::Id.eq(reward_id))
        .filter(reward::Column::TenantId.eq(tenant_id))
        .exec(db)
        .await?;
    Ok(res.rows_affected)
}
