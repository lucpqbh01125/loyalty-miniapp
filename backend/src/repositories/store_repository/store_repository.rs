use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, IntoActiveModel, PaginatorTrait, QueryFilter,
    QueryOrder, Set,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{Sku, Store, StoreInventory};
use crate::models::entities::{store, store_inventory};
use crate::models::store::{StorePublicRow, StoreRow};
use crate::repositories::base_repository::BaseRepository;

pub async fn find_store_in_tenant<C: ConnectionTrait>(
    db: &C,
    store_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let row = BaseRepository::<Store>::find_by_id_scoped(db, tenant_id, store_id).await?;
    Ok(row.map(|s| s.id))
}

pub async fn find_first_active_store_id<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let row = BaseRepository::<Store>::query_for_tenant(tenant_id)
        .filter(store::Column::IsActive.eq(true))
        .order_by_asc(store::Column::CreatedAt)
        .one(db)
        .await?;
    Ok(row.map(|s| s.id))
}

pub async fn list_all_active_stores<C: ConnectionTrait>(db: &C) -> Result<Vec<StoreRow>, AppError> {
    let rows = BaseRepository::<Store>::query()
        .filter(store::Column::IsActive.eq(true))
        .order_by_asc(store::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(StoreRow::from).collect())
}

pub async fn list_active_public_stores<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<StorePublicRow>, AppError> {
    let rows = BaseRepository::<Store>::query_for_tenant(tenant_id)
        .filter(store::Column::IsActive.eq(true))
        .order_by_asc(store::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(StorePublicRow::from).collect())
}

pub async fn count_active_stores<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<i64, AppError> {
    let count = BaseRepository::<Store>::query_for_tenant(tenant_id)
        .filter(store::Column::IsActive.eq(true))
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn insert_store<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code: &str,
    name: &str,
    address: &str,
) -> Result<StoreRow, AppError> {
    let created = BaseRepository::<Store>::create(
        db,
        store::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set(code.to_owned()),
            name: Set(name.to_owned()),
            address: Set(address.to_owned()),
            ..Default::default()
        },
    )
    .await?;
    Ok(StoreRow::from(created))
}

pub async fn seed_store_inventories_for_skus<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
) -> Result<(), AppError> {
    let skus = BaseRepository::<Sku>::query_for_tenant(tenant_id)
        .all(db)
        .await?;
    if skus.is_empty() {
        return Ok(());
    }
    let models: Vec<store_inventory::ActiveModel> = skus
        .into_iter()
        .map(|s| store_inventory::ActiveModel {
            tenant_id: Set(tenant_id),
            store_id: Set(store_id),
            sku_id: Set(s.id),
            quantity: Set(0),
            low_stock_threshold: Set(10),
            ..Default::default()
        })
        .collect();
    StoreInventory::insert_many(models)
        .on_conflict(
            OnConflict::columns([
                store_inventory::Column::StoreId,
                store_inventory::Column::SkuId,
            ])
            .do_nothing()
            .to_owned(),
        )
        .do_nothing()
        .exec(db)
        .await?;
    Ok(())
}

pub async fn list_tenant_stores<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<StoreRow>, AppError> {
    let rows = BaseRepository::<Store>::query_for_tenant(tenant_id)
        .order_by_asc(store::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(StoreRow::from).collect())
}

pub async fn lock_store_by_id<C: ConnectionTrait>(
    db: &C,
    store_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<StoreRow>, AppError> {
    let row = BaseRepository::<Store>::lock_by_id_scoped(db, tenant_id, store_id).await?;
    Ok(row.map(StoreRow::from))
}

pub async fn update_store<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    code: &str,
    name: &str,
    address: &str,
    is_active: bool,
) -> Result<StoreRow, AppError> {
    let existing = BaseRepository::<Store>::find_by_id_scoped(db, tenant_id, store_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_store_not_found")))?;
    let mut active = existing.into_active_model();
    active.code = Set(code.to_owned());
    active.name = Set(name.to_owned());
    active.address = Set(address.to_owned());
    active.is_active = Set(is_active);
    let updated = BaseRepository::<Store>::update(db, active).await?;
    Ok(StoreRow::from(updated))
}
