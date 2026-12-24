use chrono::Utc;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, IntoActiveModel, QueryFilter, QueryOrder, Set,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{Sku, Store, StoreInventory, TenantAppConfig};
use crate::models::entities::{sku, store, store_inventory, tenant_app_config};
use crate::repositories::base_repository::BaseRepository;

pub async fn ensure_app_config<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<tenant_app_config::Model, AppError> {
    if let Some(existing) = TenantAppConfig::find_by_id(tenant_id)
        .one(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
    {
        return Ok(existing);
    }

    let model = tenant_app_config::ActiveModel {
        tenant_id: Set(tenant_id),
        updated_at: Set(Utc::now()),
        ..Default::default()
    };
    BaseRepository::<TenantAppConfig>::create(db, model).await
}

pub async fn update_app_config<C: ConnectionTrait>(
    db: &C,
    active: tenant_app_config::ActiveModel,
) -> Result<tenant_app_config::Model, AppError> {
    BaseRepository::<TenantAppConfig>::update(db, active).await
}

pub async fn list_active_stores<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<store::Model>, AppError> {
    Store::find()
        .filter(store::Column::TenantId.eq(tenant_id))
        .filter(store::Column::IsActive.eq(true))
        .order_by_asc(store::Column::Name)
        .all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn list_all_stores<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<store::Model>, AppError> {
    Store::find()
        .filter(store::Column::TenantId.eq(tenant_id))
        .order_by_asc(store::Column::CreatedAt)
        .all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn find_active_store<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
) -> Result<Option<store::Model>, AppError> {
    Store::find()
        .filter(store::Column::Id.eq(store_id))
        .filter(store::Column::TenantId.eq(tenant_id))
        .filter(store::Column::IsActive.eq(true))
        .one(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn find_first_active_store<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Option<store::Model>, AppError> {
    Store::find()
        .filter(store::Column::TenantId.eq(tenant_id))
        .filter(store::Column::IsActive.eq(true))
        .order_by_asc(store::Column::CreatedAt)
        .one(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

#[allow(clippy::too_many_arguments)]
pub async fn update_store_location<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    address: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    open_hours: Option<String>,
    phone: Option<String>,
) -> Result<store::Model, AppError> {
    let existing = BaseRepository::<Store>::find_by_id_scoped(db, tenant_id, store_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_store_not_found")))?;

    let mut active = existing.into_active_model();
    if let Some(addr) = address {
        active.address = Set(addr);
    }
    if latitude.is_some() {
        active.latitude = Set(latitude);
    }
    if longitude.is_some() {
        active.longitude = Set(longitude);
    }
    if open_hours.is_some() {
        active.open_hours = Set(open_hours);
    }
    if phone.is_some() {
        active.phone = Set(phone);
    }
    BaseRepository::<Store>::update(db, active).await
}

pub async fn list_active_skus_with_inventory<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    category: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<(sku::Model, i32)>, AppError> {
    let mut query = Sku::find()
        .filter(sku::Column::TenantId.eq(tenant_id))
        .filter(sku::Column::IsActive.eq(true));

    if let Some(cat) = category {
        query = query.filter(sku::Column::Category.eq(cat));
    }

    let skus = query
        .order_by_asc(sku::Column::Category)
        .order_by_asc(sku::Column::Name)
        .all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let invs = StoreInventory::find()
        .filter(store_inventory::Column::TenantId.eq(tenant_id))
        .filter(store_inventory::Column::StoreId.eq(store_id))
        .all(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let search_lower = search.map(str::to_lowercase);
    let result = skus
        .into_iter()
        .filter(|s| match &search_lower {
            Some(q) => {
                s.name.to_lowercase().contains(q) || s.sku_code.to_lowercase().contains(q)
            }
            None => true,
        })
        .map(|s| {
            let qty = invs
                .iter()
                .find(|inv| inv.sku_id == s.id)
                .map(|inv| inv.quantity)
                .unwrap_or(0);
            (s, qty)
        })
        .collect();

    Ok(result)
}
