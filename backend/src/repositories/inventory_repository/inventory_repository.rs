use chrono::Utc;
use sea_orm::sea_query::{Expr, OnConflict};
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, JoinType, QueryFilter, QueryOrder, QuerySelect,
    RelationTrait, Set,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{StockInReceipt, StoreInventory};
use crate::models::entities::{sku, stock_in_receipt, store_inventory, supplier};
use crate::models::inventory::StockInReceiptView;
use crate::repositories::base_repository::BaseRepository;

pub async fn list_stock_in_receipts<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<StockInReceiptView>, AppError> {
    let rows = BaseRepository::<StockInReceipt>::query_for_tenant(tenant_id)
        .join(
            JoinType::InnerJoin,
            stock_in_receipt::Relation::Supplier.def(),
        )
        .join(JoinType::InnerJoin, stock_in_receipt::Relation::Sku.def())
        .select_only()
        .column(stock_in_receipt::Column::Id)
        .column(stock_in_receipt::Column::StoreId)
        .column_as(supplier::Column::Name, "supplier_name")
        .column(sku::Column::SkuCode)
        .column_as(sku::Column::Name, "sku_name")
        .column(stock_in_receipt::Column::Quantity)
        .column(stock_in_receipt::Column::UnitCostVnd)
        .column(stock_in_receipt::Column::TotalCostVnd)
        .column(stock_in_receipt::Column::Note)
        .column(stock_in_receipt::Column::CreatedBy)
        .column(stock_in_receipt::Column::CreatedAt)
        .order_by_desc(stock_in_receipt::Column::CreatedAt)
        .limit(50)
        .into_model::<StockInReceiptView>()
        .all(db)
        .await?;
    Ok(rows)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_stock_in_receipt<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    supplier_id: Uuid,
    sku_id: Uuid,
    quantity: i32,
    unit_cost_vnd: i64,
    total_cost_vnd: i64,
    note: &str,
    created_by: &str,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<StockInReceipt>::create(
        db,
        stock_in_receipt::ActiveModel {
            tenant_id: Set(tenant_id),
            store_id: Set(store_id),
            supplier_id: Set(supplier_id),
            sku_id: Set(sku_id),
            quantity: Set(quantity),
            unit_cost_vnd: Set(unit_cost_vnd),
            total_cost_vnd: Set(total_cost_vnd),
            note: Set(note.to_owned()),
            created_by: Set(created_by.to_owned()),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

pub async fn upsert_stock_in_inventory<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    sku_id: Uuid,
    quantity: i32,
) -> Result<i32, AppError> {
    StoreInventory::insert(store_inventory::ActiveModel {
        tenant_id: Set(tenant_id),
        store_id: Set(store_id),
        sku_id: Set(sku_id),
        quantity: Set(quantity),
        low_stock_threshold: Set(10),
        updated_at: Set(Utc::now()),
        ..Default::default()
    })
    .on_conflict(
        OnConflict::columns([
            store_inventory::Column::StoreId,
            store_inventory::Column::SkuId,
        ])
        .value(
            store_inventory::Column::Quantity,
            Expr::cust("store_inventories.quantity + EXCLUDED.quantity"),
        )
        .value(store_inventory::Column::UpdatedAt, Expr::current_timestamp())
        .to_owned(),
    )
    .exec(db)
    .await?;

    let row = BaseRepository::<StoreInventory>::query_for_tenant(tenant_id)
        .filter(store_inventory::Column::StoreId.eq(store_id))
        .filter(store_inventory::Column::SkuId.eq(sku_id))
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_inventory_not_found")))?;
    Ok(row.quantity)
}

pub async fn upsert_inventory_threshold<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    sku_id: Uuid,
    threshold: i32,
) -> Result<(), AppError> {
    StoreInventory::insert(store_inventory::ActiveModel {
        tenant_id: Set(tenant_id),
        store_id: Set(store_id),
        sku_id: Set(sku_id),
        quantity: Set(0),
        low_stock_threshold: Set(threshold),
        updated_at: Set(Utc::now()),
        ..Default::default()
    })
    .on_conflict(
        OnConflict::columns([
            store_inventory::Column::StoreId,
            store_inventory::Column::SkuId,
        ])
        .update_columns([
            store_inventory::Column::LowStockThreshold,
            store_inventory::Column::UpdatedAt,
        ])
        .to_owned(),
    )
    .exec(db)
    .await?;
    Ok(())
}

pub async fn lock_inventory_qty_and_threshold<C: ConnectionTrait>(
    db: &C,
    store_id: Uuid,
    sku_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<(i32, i32)>, AppError> {
    let row = BaseRepository::<StoreInventory>::query_for_tenant(tenant_id)
        .filter(store_inventory::Column::StoreId.eq(store_id))
        .filter(store_inventory::Column::SkuId.eq(sku_id))
        .lock_exclusive()
        .one(db)
        .await?;
    Ok(row.map(|r| (r.quantity, r.low_stock_threshold)))
}

pub async fn upsert_inventory_adjustment<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    sku_id: Uuid,
    new_quantity: i32,
    low_stock_threshold: i32,
) -> Result<(), AppError> {
    StoreInventory::insert(store_inventory::ActiveModel {
        tenant_id: Set(tenant_id),
        store_id: Set(store_id),
        sku_id: Set(sku_id),
        quantity: Set(new_quantity),
        low_stock_threshold: Set(low_stock_threshold),
        updated_at: Set(Utc::now()),
        ..Default::default()
    })
    .on_conflict(
        OnConflict::columns([
            store_inventory::Column::StoreId,
            store_inventory::Column::SkuId,
        ])
        .update_columns([
            store_inventory::Column::Quantity,
            store_inventory::Column::LowStockThreshold,
            store_inventory::Column::UpdatedAt,
        ])
        .to_owned(),
    )
    .exec(db)
    .await?;
    Ok(())
}
