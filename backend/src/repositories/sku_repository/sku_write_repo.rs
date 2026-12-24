use sea_orm::{ConnectionTrait, EntityTrait, IntoActiveModel, Set};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{Sku, Store, StoreInventory};
use crate::models::entities::{sku, store_inventory};
use crate::repositories::base_repository::BaseRepository;

#[allow(clippy::too_many_arguments)]
pub async fn insert_sku<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    sku_code: &str,
    barcode: &str,
    name: &str,
    category: &str,
    description: &str,
    image_url: &str,
    sale_price_vnd: i64,
    cost_price_vnd: i64,
    unit: &str,
    bonus_points: i32,
    is_active: bool,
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
            sale_price_vnd: Set(sale_price_vnd),
            cost_price_vnd: Set(cost_price_vnd),
            unit: Set(unit.to_owned()),
            bonus_points: Set(bonus_points),
            is_active: Set(is_active),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

pub async fn seed_sku_inventories_across_stores<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    sku_id: Uuid,
    initial_store_id: Uuid,
    initial_quantity: i32,
    low_stock_threshold: i32,
) -> Result<(), AppError> {
    let stores = BaseRepository::<Store>::query_for_tenant(tenant_id)
        .all(db)
        .await?;
    if stores.is_empty() {
        return Ok(());
    }
    let models: Vec<store_inventory::ActiveModel> = stores
        .into_iter()
        .map(|st| store_inventory::ActiveModel {
            tenant_id: Set(tenant_id),
            store_id: Set(st.id),
            sku_id: Set(sku_id),
            quantity: Set(if st.id == initial_store_id {
                initial_quantity
            } else {
                0
            }),
            low_stock_threshold: Set(low_stock_threshold),
            ..Default::default()
        })
        .collect();
    StoreInventory::insert_many(models).exec(db).await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn update_sku<C: ConnectionTrait>(
    db: &C,
    sku_id: Uuid,
    tenant_id: Uuid,
    barcode: &str,
    name: &str,
    category: &str,
    description: &str,
    image_url: &str,
    sale_price_vnd: i64,
    cost_price_vnd: i64,
    unit: &str,
    bonus_points: Option<i32>,
    is_active: bool,
) -> Result<(), AppError> {
    let existing = BaseRepository::<Sku>::find_by_id_scoped(db, tenant_id, sku_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_sku_not_found")))?;
    let mut active = existing.into_active_model();
    active.barcode = Set(barcode.to_owned());
    active.name = Set(name.to_owned());
    active.category = Set(category.to_owned());
    active.description = Set(description.to_owned());
    active.image_url = Set(image_url.to_owned());
    active.sale_price_vnd = Set(sale_price_vnd);
    active.cost_price_vnd = Set(cost_price_vnd);
    active.unit = Set(unit.to_owned());
    if let Some(pts) = bonus_points {
        active.bonus_points = Set(pts);
    }
    active.is_active = Set(is_active);
    BaseRepository::<Sku>::update(db, active).await?;
    Ok(())
}

pub async fn toggle_sku<C: ConnectionTrait>(
    db: &C,
    sku_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<(String, String, bool)>, AppError> {
    let Some(existing) = BaseRepository::<Sku>::find_by_id_scoped(db, tenant_id, sku_id).await?
    else {
        return Ok(None);
    };
    let next_active = !existing.is_active;
    let mut active = existing.into_active_model();
    active.is_active = Set(next_active);
    let updated = BaseRepository::<Sku>::update(db, active).await?;
    Ok(Some((updated.sku_code, updated.name, updated.is_active)))
}
