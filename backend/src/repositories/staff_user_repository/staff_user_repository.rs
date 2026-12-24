use sea_orm::{
    ColumnTrait, ConnectionTrait, IntoActiveModel, JoinType, QueryFilter, QueryOrder, QuerySelect,
    RelationTrait, Set,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::StaffUser;
use crate::models::entities::{staff_user, store};
use crate::models::staff_user::StaffUserView;
use crate::repositories::base_repository::BaseRepository;

pub async fn list_staff<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<StaffUserView>, AppError> {
    let rows = BaseRepository::<StaffUser>::query_for_tenant(tenant_id)
        .join(JoinType::LeftJoin, staff_user::Relation::Store.def())
        .select_only()
        .column(staff_user::Column::Id)
        .column(staff_user::Column::StoreId)
        .column_as(store::Column::Code, "store_code")
        .column_as(store::Column::Name, "store_name")
        .column(staff_user::Column::Username)
        .column(staff_user::Column::FullName)
        .column(staff_user::Column::Role)
        .column(staff_user::Column::IsActive)
        .column(staff_user::Column::CreatedAt)
        .order_by_desc(staff_user::Column::IsActive)
        .order_by_asc(staff_user::Column::Role)
        .order_by_asc(staff_user::Column::CreatedAt)
        .into_model::<StaffUserView>()
        .all(db)
        .await?;
    Ok(rows)
}

pub async fn find_staff_view_by_id<C: ConnectionTrait>(
    db: &C,
    staff_id: Uuid,
) -> Result<StaffUserView, AppError> {
    let row = BaseRepository::<StaffUser>::query()
        .filter(staff_user::Column::Id.eq(staff_id))
        .join(JoinType::LeftJoin, staff_user::Relation::Store.def())
        .select_only()
        .column(staff_user::Column::Id)
        .column(staff_user::Column::StoreId)
        .column_as(store::Column::Code, "store_code")
        .column_as(store::Column::Name, "store_name")
        .column(staff_user::Column::Username)
        .column(staff_user::Column::FullName)
        .column(staff_user::Column::Role)
        .column(staff_user::Column::IsActive)
        .column(staff_user::Column::CreatedAt)
        .into_model::<StaffUserView>()
        .one(db)
        .await?;
    row.ok_or_else(|| AppError::NotFound(ts("repo_staff_not_found")))
}

pub async fn insert_staff<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Option<Uuid>,
    username: &str,
    full_name: &str,
    role: &str,
    is_active: bool,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<StaffUser>::create(
        db,
        staff_user::ActiveModel {
            tenant_id: Set(tenant_id),
            store_id: Set(store_id),
            username: Set(username.to_owned()),
            full_name: Set(full_name.to_owned()),
            role: Set(role.to_owned()),
            is_active: Set(is_active),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

pub async fn update_staff<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    staff_id: Uuid,
    full_name: &str,
    role: &str,
    store_id: Option<Uuid>,
    is_active: Option<bool>,
) -> Result<Option<(Uuid, String)>, AppError> {
    let Some(existing) =
        BaseRepository::<StaffUser>::find_by_id_scoped(db, tenant_id, staff_id).await?
    else {
        return Ok(None);
    };
    let mut active = existing.into_active_model();
    active.full_name = Set(full_name.to_owned());
    active.role = Set(role.to_owned());
    active.store_id = Set(store_id);
    if let Some(flag) = is_active {
        active.is_active = Set(flag);
    }
    let updated = BaseRepository::<StaffUser>::update(db, active).await?;
    Ok(Some((updated.id, updated.username)))
}

pub async fn toggle_staff<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    staff_id: Uuid,
) -> Result<Option<(Uuid, String, bool)>, AppError> {
    let Some(existing) =
        BaseRepository::<StaffUser>::find_by_id_scoped(db, tenant_id, staff_id).await?
    else {
        return Ok(None);
    };
    let next_active = !existing.is_active;
    let mut active = existing.into_active_model();
    active.is_active = Set(next_active);
    let updated = BaseRepository::<StaffUser>::update(db, active).await?;
    Ok(Some((updated.id, updated.username, updated.is_active)))
}
