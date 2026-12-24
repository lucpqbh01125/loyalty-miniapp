use sea_orm::{ConnectionTrait, IntoActiveModel, QueryOrder, Set};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::Supplier;
use crate::models::entities::supplier;
use crate::models::inventory::SupplierView;
use crate::repositories::base_repository::BaseRepository;

pub async fn list_suppliers<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<SupplierView>, AppError> {
    let rows = BaseRepository::<Supplier>::query_for_tenant(tenant_id)
        .order_by_asc(supplier::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(SupplierView::from).collect())
}

pub async fn insert_supplier<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code: &str,
    name: &str,
    phone: &str,
    address: &str,
) -> Result<SupplierView, AppError> {
    let created = BaseRepository::<Supplier>::create(
        db,
        supplier::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set(code.to_owned()),
            name: Set(name.to_owned()),
            phone: Set(phone.to_owned()),
            address: Set(address.to_owned()),
            ..Default::default()
        },
    )
    .await?;
    Ok(SupplierView::from(created))
}

pub async fn update_supplier<C: ConnectionTrait>(
    db: &C,
    supplier_id: Uuid,
    tenant_id: Uuid,
    name: &str,
    phone: &str,
    address: &str,
) -> Result<Option<SupplierView>, AppError> {
    let Some(existing) =
        BaseRepository::<Supplier>::find_by_id_scoped(db, tenant_id, supplier_id).await?
    else {
        return Ok(None);
    };
    let mut active = existing.into_active_model();
    active.name = Set(name.to_owned());
    active.phone = Set(phone.to_owned());
    active.address = Set(address.to_owned());
    let updated = BaseRepository::<Supplier>::update(db, active).await?;
    Ok(Some(SupplierView::from(updated)))
}
