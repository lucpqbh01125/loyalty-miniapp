use chrono::{DateTime, Utc};
use sea_orm::sea_query::{Expr, Func};
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, FromQueryResult, JoinType, PaginatorTrait,
    QueryFilter, QuerySelect, RelationTrait, Set,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{
    Member, PosBill, PosBillItem, Redemption, Sku, StoreInventory,
};
use crate::models::entities::{pos_bill, pos_bill_item, redemption, reward, sku, store_inventory};
use crate::repositories::base_repository::BaseRepository;

#[derive(Debug, FromQueryResult)]
struct DiscountRow {
    discount_vnd: i64,
}

pub async fn find_sku_price_and_bonus<C: ConnectionTrait>(
    db: &C,
    sku_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<(i64, i32)>, AppError> {
    let row = BaseRepository::<Sku>::find_by_id_scoped(db, tenant_id, sku_id).await?;
    Ok(row.map(|s| (s.sale_price_vnd, s.bonus_points)))
}

pub async fn find_active_voucher_discount<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code_upper: &str,
) -> Result<Option<i64>, AppError> {
    let row = BaseRepository::<Redemption>::query_for_tenant(tenant_id)
        .filter(Expr::expr(Func::upper(Expr::col(redemption::Column::OneTimeCode))).eq(code_upper))
        .filter(redemption::Column::Status.eq("RESERVED"))
        .filter(redemption::Column::ExpiresAt.gt(Utc::now()))
        .join(JoinType::InnerJoin, redemption::Relation::Reward.def())
        .select_only()
        .column(reward::Column::DiscountVnd)
        .into_model::<DiscountRow>()
        .one(db)
        .await?;
    Ok(row.map(|r| r.discount_vnd))
}

pub async fn find_member_tier<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<String>, AppError> {
    let row = BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, member_id).await?;
    Ok(row.map(|m| m.tier))
}

pub async fn find_active_sku_for_bill<C: ConnectionTrait>(
    db: &C,
    sku_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<(Uuid, String, i64, i32)>, AppError> {
    let row = BaseRepository::<Sku>::query_for_tenant(tenant_id)
        .filter(sku::Column::Id.eq(sku_id))
        .filter(sku::Column::IsActive.eq(true))
        .one(db)
        .await?;
    Ok(row.map(|s| (s.id, s.name, s.sale_price_vnd, s.bonus_points)))
}

pub async fn lock_store_inventory_qty<C: ConnectionTrait>(
    db: &C,
    store_id: Uuid,
    sku_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<i32>, AppError> {
    let row = BaseRepository::<StoreInventory>::query_for_tenant(tenant_id)
        .filter(store_inventory::Column::StoreId.eq(store_id))
        .filter(store_inventory::Column::SkuId.eq(sku_id))
        .lock_exclusive()
        .one(db)
        .await?;
    Ok(row.map(|r| r.quantity))
}

pub async fn decrement_store_inventory<C: ConnectionTrait>(
    db: &C,
    qty: i32,
    store_id: Uuid,
    sku_id: Uuid,
    tenant_id: Uuid,
) -> Result<(), AppError> {
    StoreInventory::update_many()
        .col_expr(
            store_inventory::Column::Quantity,
            Expr::col(store_inventory::Column::Quantity).sub(qty),
        )
        .col_expr(
            store_inventory::Column::UpdatedAt,
            Expr::current_timestamp().into(),
        )
        .filter(store_inventory::Column::StoreId.eq(store_id))
        .filter(store_inventory::Column::SkuId.eq(sku_id))
        .filter(store_inventory::Column::TenantId.eq(tenant_id))
        .exec(db)
        .await?;
    Ok(())
}

pub async fn increment_store_inventory<C: ConnectionTrait>(
    db: &C,
    qty: i32,
    store_id: Uuid,
    sku_id: Uuid,
    tenant_id: Uuid,
) -> Result<(), AppError> {
    StoreInventory::update_many()
        .col_expr(
            store_inventory::Column::Quantity,
            Expr::col(store_inventory::Column::Quantity).add(qty),
        )
        .col_expr(
            store_inventory::Column::UpdatedAt,
            Expr::current_timestamp().into(),
        )
        .filter(store_inventory::Column::StoreId.eq(store_id))
        .filter(store_inventory::Column::SkuId.eq(sku_id))
        .filter(store_inventory::Column::TenantId.eq(tenant_id))
        .exec(db)
        .await?;
    Ok(())
}

pub async fn count_tenant_bills<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<i64, AppError> {
    let count = BaseRepository::<PosBill>::query_for_tenant(tenant_id)
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn lock_member_for_bill<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<(String, String, String), AppError> {
    let row = BaseRepository::<Member>::lock_by_id_scoped(db, tenant_id, member_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
    Ok((row.tier, row.full_name, row.member_code))
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_pos_bill<C: ConnectionTrait>(
    db: &C,
    bill_id: Uuid,
    tenant_id: Uuid,
    store_id: Uuid,
    bill_number: &str,
    member_id: Option<Uuid>,
    subtotal_vnd: i64,
    discount_vnd: i64,
    total_vnd: i64,
    payment_method: &str,
    points_earned: i64,
    redemption_id: Option<Uuid>,
    note: &str,
    cash_received_vnd: Option<i64>,
    change_due_vnd: Option<i64>,
    claim_code: Option<&str>,
    claimable_points: i64,
    claim_expires_at: Option<DateTime<Utc>>,
) -> Result<(), AppError> {
    BaseRepository::<PosBill>::create(
        db,
        pos_bill::ActiveModel {
            id: Set(bill_id),
            tenant_id: Set(tenant_id),
            store_id: Set(store_id),
            bill_number: Set(bill_number.to_owned()),
            member_id: Set(member_id),
            subtotal_vnd: Set(subtotal_vnd),
            discount_vnd: Set(discount_vnd),
            total_vnd: Set(total_vnd),
            payment_method: Set(payment_method.to_owned()),
            points_earned: Set(points_earned),
            redemption_id: Set(redemption_id),
            status: Set("COMPLETED".to_owned()),
            note: Set(note.to_owned()),
            cash_received_vnd: Set(cash_received_vnd),
            change_due_vnd: Set(change_due_vnd),
            claim_code: Set(claim_code.map(ToOwned::to_owned)),
            claimable_points: Set(claimable_points),
            claim_expires_at: Set(claim_expires_at),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_pos_bill_item<C: ConnectionTrait>(
    db: &C,
    bill_id: Uuid,
    sku_id: Uuid,
    sku_name: &str,
    quantity: i32,
    unit_price_vnd: i64,
    line_total_vnd: i64,
    note: &str,
) -> Result<(), AppError> {
    BaseRepository::<PosBillItem>::create(
        db,
        pos_bill_item::ActiveModel {
            bill_id: Set(bill_id),
            sku_id: Set(Some(sku_id)),
            sku_name: Set(sku_name.to_owned()),
            quantity: Set(quantity),
            unit_price_vnd: Set(unit_price_vnd),
            line_total_vnd: Set(line_total_vnd),
            note: Set(note.to_owned()),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}
