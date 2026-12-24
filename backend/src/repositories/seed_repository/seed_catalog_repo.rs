use sea_orm::{ConnectionTrait, Set};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{
    Reward, Sku, StockInReceipt, StoreInventory, Supplier,
};
use crate::models::entities::{reward, sku, stock_in_receipt, store_inventory, supplier};
use crate::repositories::base_repository::BaseRepository;

pub async fn insert_demo_supplier<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code: &str,
    name: &str,
    phone: &str,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<Supplier>::create(
        db,
        supplier::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set(code.to_owned()),
            name: Set(name.to_owned()),
            phone: Set(phone.to_owned()),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_demo_sku<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    sku_code: &str,
    barcode: &str,
    name: &str,
    category: &str,
    description: &str,
    image_url: &str,
    sale_price: i64,
    cost_price: i64,
    unit: &str,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<Sku>::create(
        db,
        sku::ActiveModel {
            tenant_id: Set(tenant_id),
            sku_code: Set(sku_code.to_owned()),
            barcode: Set(barcode.to_owned()),
            name: Set(name.to_owned()),
            category: Set(category.to_owned()),
            description: Set(description.to_owned()),
            image_url: Set(image_url.to_owned()),
            sale_price_vnd: Set(sale_price),
            cost_price_vnd: Set(cost_price),
            unit: Set(unit.to_owned()),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

pub async fn insert_demo_store_inventory<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    sku_id: Uuid,
    init_qty: i32,
) -> Result<(), AppError> {
    BaseRepository::<StoreInventory>::create(
        db,
        store_inventory::ActiveModel {
            tenant_id: Set(tenant_id),
            store_id: Set(store_id),
            sku_id: Set(sku_id),
            quantity: Set(init_qty),
            low_stock_threshold: Set(10),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

pub async fn insert_demo_initial_stock_in<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    supplier_id: Uuid,
    sku_id: Uuid,
) -> Result<(), AppError> {
    BaseRepository::<StockInReceipt>::create(
        db,
        stock_in_receipt::ActiveModel {
            tenant_id: Set(tenant_id),
            store_id: Set(store_id),
            supplier_id: Set(supplier_id),
            sku_id: Set(sku_id),
            quantity: Set(20),
            unit_cost_vnd: Set(80_000),
            total_cost_vnd: Set(1_600_000),
            note: Set("Nhập kho khởi tạo kỳ đầu".to_owned()),
            created_by: Set("STAFF_POS".to_owned()),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_demo_reward<C: ConnectionTrait>(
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
) -> Result<(), AppError> {
    BaseRepository::<Reward>::create(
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
            stock_reserved: Set(0),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}
