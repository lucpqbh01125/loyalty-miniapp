use sea_orm::{
    ColumnTrait, ConnectionTrait, DbBackend, IntoActiveModel, QueryFilter, QueryOrder, Set,
    Statement,
};
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{Member, Tenant};
use crate::models::entities::{member, tenant};
use crate::models::tenant::{SampleMemberRow, TenantApiAuthRow, TenantRow};
use crate::repositories::base_repository::BaseRepository;

pub async fn ping_db<C: ConnectionTrait>(db: &C) -> Result<bool, AppError> {
    let row = db
        .query_one(Statement::from_string(DbBackend::Postgres, "SELECT 1"))
        .await?;
    Ok(row.is_some())
}

pub async fn list_active_tenants<C: ConnectionTrait>(db: &C) -> Result<Vec<TenantRow>, AppError> {
    let rows = BaseRepository::<Tenant>::query()
        .filter(tenant::Column::IsActive.eq(true))
        .order_by_asc(tenant::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(TenantRow::from).collect())
}

pub async fn list_sample_members<C: ConnectionTrait>(
    db: &C,
) -> Result<Vec<SampleMemberRow>, AppError> {
    let rows = BaseRepository::<Member>::query()
        .filter(member::Column::IsActive.eq(true))
        .filter(member::Column::MergedIntoMemberId.is_null())
        .order_by_desc(member::Column::LifetimePoints)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(SampleMemberRow::from).collect())
}

pub async fn find_active_tenant_by_api_key_hash<C: ConnectionTrait>(
    db: &C,
    key_hash: &str,
) -> Result<Option<TenantApiAuthRow>, AppError> {
    let row = BaseRepository::<Tenant>::query()
        .filter(tenant::Column::ApiKeyHash.eq(key_hash))
        .filter(tenant::Column::IsActive.eq(true))
        .one(db)
        .await?;
    Ok(row.map(TenantApiAuthRow::from))
}

pub async fn fetch_tenant_plan<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<String, AppError> {
    let row = BaseRepository::<Tenant>::find_by_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;
    Ok(row.saas_plan)
}

pub async fn fetch_tenant_plan_and_quota<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<(String, Option<i32>), AppError> {
    let row = BaseRepository::<Tenant>::find_by_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;
    Ok((row.saas_plan, row.max_stores_override))
}

pub async fn fetch_tenant_code<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<String, AppError> {
    let row = BaseRepository::<Tenant>::find_by_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;
    Ok(row.code)
}

pub async fn fetch_tenant_meta<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<(String, String, Value), AppError> {
    let row = BaseRepository::<Tenant>::find_by_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;
    Ok((row.code, row.name, row.whitelabel_config))
}

pub async fn fetch_whitelabel_and_plan<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<(Value, String), AppError> {
    let row = BaseRepository::<Tenant>::find_by_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;
    Ok((row.whitelabel_config, row.saas_plan))
}

pub async fn update_whitelabel<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    brand_name: Option<&str>,
    whitelabel_config: &Value,
    saas_plan: &str,
) -> Result<(), AppError> {
    let existing = BaseRepository::<Tenant>::find_by_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;
    let mut active = existing.into_active_model();
    if let Some(name) = brand_name {
        active.name = Set(name.to_owned());
    }
    active.whitelabel_config = Set(whitelabel_config.clone());
    active.saas_plan = Set(saas_plan.to_owned());
    BaseRepository::<Tenant>::update(db, active).await?;
    Ok(())
}
