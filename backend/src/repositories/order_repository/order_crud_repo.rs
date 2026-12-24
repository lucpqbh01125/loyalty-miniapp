use std::collections::HashMap;

use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, IntoActiveModel, QueryFilter, QueryOrder,
    QuerySelect, Set,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{
    LoyaltyRule, Order, OrderItem, Sku, Store, StoreInventory,
};
use crate::models::entities::{loyalty_rule, order, order_item, sku, store, store_inventory};
use crate::repositories::base_repository::BaseRepository;

pub async fn find_active_sku<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    sku_id: Uuid,
) -> Result<Option<sku::Model>, AppError> {
    Sku::find()
        .filter(sku::Column::Id.eq(sku_id))
        .filter(sku::Column::TenantId.eq(tenant_id))
        .filter(sku::Column::IsActive.eq(true))
        .one(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn lock_store_inventory<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    sku_id: Uuid,
) -> Result<Option<store_inventory::Model>, AppError> {
    StoreInventory::find()
        .filter(store_inventory::Column::TenantId.eq(tenant_id))
        .filter(store_inventory::Column::StoreId.eq(store_id))
        .filter(store_inventory::Column::SkuId.eq(sku_id))
        .lock_exclusive()
        .one(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn update_inventory_quantity<C: ConnectionTrait>(
    db: &C,
    inv: store_inventory::Model,
    new_quantity: i32,
) -> Result<(), AppError> {
    let mut active = inv.into_active_model();
    active.quantity = Set(new_quantity);
    active.updated_at = Set(Utc::now());
    BaseRepository::<StoreInventory>::update(db, active).await?;
    Ok(())
}

pub async fn insert_order<C: ConnectionTrait>(
    db: &C,
    model: order::ActiveModel,
) -> Result<order::Model, AppError> {
    BaseRepository::<Order>::create(db, model).await
}

pub async fn insert_order_item<C: ConnectionTrait>(
    db: &C,
    model: order_item::ActiveModel,
) -> Result<order_item::Model, AppError> {
    BaseRepository::<OrderItem>::create(db, model).await
}

pub async fn list_member_orders<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<order::Model>, AppError> {
    Order::find()
        .filter(order::Column::TenantId.eq(tenant_id))
        .filter(order::Column::MemberId.eq(member_id))
        .order_by_desc(order::Column::CreatedAt)
        .limit(50)
        .all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn list_tenant_orders<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<order::Model>, AppError> {
    Order::find()
        .filter(order::Column::TenantId.eq(tenant_id))
        .order_by_desc(order::Column::CreatedAt)
        .limit(100)
        .all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn lock_order<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    order_id: Uuid,
) -> Result<Option<order::Model>, AppError> {
    BaseRepository::<Order>::lock_by_id_scoped(db, tenant_id, order_id).await
}

pub async fn update_order_status<C: ConnectionTrait>(
    db: &C,
    existing: order::Model,
    target_status: &str,
    points_earned: i64,
    cancel_reason: Option<String>,
) -> Result<order::Model, AppError> {
    let mut active = existing.into_active_model();
    active.status = Set(target_status.to_owned());
    if target_status == "COMPLETED" {
        active.payment_status = Set("PAID".to_owned());
        active.points_earned = Set(points_earned);
    }
    if let Some(reason) = cancel_reason {
        active.cancel_reason = Set(Some(reason));
    }
    active.updated_at = Set(Utc::now());
    BaseRepository::<Order>::update(db, active).await
}

pub async fn list_items_for_orders<C: ConnectionTrait>(
    db: &C,
    order_ids: &[Uuid],
) -> Result<Vec<order_item::Model>, AppError> {
    if order_ids.is_empty() {
        return Ok(Vec::new());
    }
    OrderItem::find()
        .filter(order_item::Column::OrderId.is_in(order_ids.to_vec()))
        .order_by_asc(order_item::Column::Id)
        .all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn load_store_names<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<HashMap<Uuid, String>, AppError> {
    let stores = Store::find()
        .filter(store::Column::TenantId.eq(tenant_id))
        .all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(stores.into_iter().map(|s| (s.id, s.name)).collect())
}

pub async fn find_active_loyalty_rule<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Option<loyalty_rule::Model>, AppError> {
    LoyaltyRule::find()
        .filter(loyalty_rule::Column::TenantId.eq(tenant_id))
        .filter(loyalty_rule::Column::IsActive.eq(true))
        .order_by_desc(loyalty_rule::Column::Version)
        .one(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub fn decimal_from_i64(val: i64) -> Decimal {
    Decimal::from(val)
}
