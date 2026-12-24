use chrono::{DateTime, Utc};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbBackend, EntityTrait, FromQueryResult, IntoActiveModel,
    QueryFilter, QueryOrder, QuerySelect, Set, Statement,
};
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::Tenant;
use crate::models::entities::tenant;
use crate::models::platform::PlatformTenantSummaryRow;
use crate::repositories::base_repository::BaseRepository;

pub async fn fetch_first_any_tenant_id<C: ConnectionTrait>(
    db: &C,
) -> Result<Option<Uuid>, AppError> {
    let row = BaseRepository::<Tenant>::query()
        .order_by_asc(tenant::Column::CreatedAt)
        .one(db)
        .await?;
    Ok(row.map(|t| t.id))
}

pub async fn list_all_tenants_basic<C: ConnectionTrait>(
    db: &C,
) -> Result<Vec<tenant::Model>, AppError> {
    Ok(BaseRepository::<Tenant>::query()
        .order_by_asc(tenant::Column::CreatedAt)
        .all(db)
        .await?)
}

pub async fn list_all_tenants_summary<C: ConnectionTrait>(
    db: &C,
) -> Result<Vec<PlatformTenantSummaryRow>, AppError> {
    let sql = "SELECT \
        t.id, t.code, t.name, t.saas_plan, t.is_active, t.open_api_enabled, \
        t.max_stores_override, \
        COALESCE(t.max_stores_override::bigint, \
            CASE t.saas_plan WHEN 'BASIC' THEN 2 WHEN 'BUSINESS' THEN 15 ELSE 999 END)::bigint AS effective_max_stores, \
        t.contract_note, t.contact_email, t.expires_at, t.api_key_preview, t.whitelabel_config, \
        (SELECT COUNT(*)::bigint FROM stores s WHERE s.tenant_id = t.id) AS stores_count, \
        (SELECT COUNT(*)::bigint FROM stores s WHERE s.tenant_id = t.id AND s.is_active = TRUE) AS active_stores_count, \
        (SELECT COUNT(*)::bigint FROM members m WHERE m.tenant_id = t.id AND m.is_active = TRUE AND m.merged_into_member_id IS NULL) AS members_count, \
        (SELECT COUNT(*)::bigint FROM pos_bills b WHERE b.tenant_id = t.id AND b.status = 'COMPLETED') AS completed_bills_count, \
        (SELECT COALESCE(SUM(b.total_vnd), 0)::bigint FROM pos_bills b WHERE b.tenant_id = t.id AND b.status = 'COMPLETED') AS revenue_vnd, \
        (SELECT COALESCE(SUM(m.available_points), 0)::bigint FROM members m WHERE m.tenant_id = t.id AND m.is_active = TRUE AND m.merged_into_member_id IS NULL) AS circulating_points, \
        (SELECT COUNT(*)::bigint FROM pos_connectors pc WHERE pc.tenant_id = t.id AND pc.is_active = TRUE) AS pos_connectors_count, \
        (SELECT COALESCE(SUM(pc.total_synced_orders), 0)::bigint FROM pos_connectors pc WHERE pc.tenant_id = t.id) AS synced_pos_orders, \
        t.created_at \
        FROM tenants t \
        ORDER BY t.created_at DESC";

    let stmt = Statement::from_string(DbBackend::Postgres, sql);
    Ok(PlatformTenantSummaryRow::find_by_statement(stmt)
        .all(db)
        .await?)
}

pub async fn lock_tenant_by_id<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Option<tenant::Model>, AppError> {
    Ok(Tenant::find()
        .filter(tenant::Column::Id.eq(tenant_id))
        .lock_exclusive()
        .one(db)
        .await?)
}

#[allow(clippy::too_many_arguments)]
pub async fn update_tenant_governance_tx<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    name: Option<&str>,
    saas_plan: &str,
    max_stores_override: Option<i32>,
    clear_max_stores_override: bool,
    open_api_enabled: bool,
    contact_email: &str,
    contract_note: &str,
    expires_at: Option<DateTime<Utc>>,
    clear_expires_at: bool,
) -> Result<tenant::Model, AppError> {
    let existing = lock_tenant_by_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;

    let mut wl = existing.whitelabel_config.clone();
    let mut active = existing.into_active_model();

    if let Some(next_name) = name.map(str::trim).filter(|s| !s.is_empty()) {
        active.name = Set(next_name.to_owned());
        if let Some(obj) = wl.as_object_mut() {
            obj.insert("brand_name".to_string(), Value::String(next_name.to_owned()));
        }
        active.whitelabel_config = Set(wl);
    }

    active.saas_plan = Set(saas_plan.to_owned());
    if clear_max_stores_override {
        active.max_stores_override = Set(None);
    } else if max_stores_override.is_some() {
        active.max_stores_override = Set(max_stores_override);
    }
    active.open_api_enabled = Set(open_api_enabled);
    active.contact_email = Set(contact_email.to_owned());
    active.contract_note = Set(contract_note.to_owned());
    if clear_expires_at {
        active.expires_at = Set(None);
    } else if expires_at.is_some() {
        active.expires_at = Set(expires_at);
    }

    BaseRepository::<Tenant>::update(db, active).await
}

pub async fn set_tenant_active_tx<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    is_active: bool,
) -> Result<tenant::Model, AppError> {
    let existing = lock_tenant_by_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;
    let mut active = existing.into_active_model();
    active.is_active = Set(is_active);
    BaseRepository::<Tenant>::update(db, active).await
}

pub async fn rotate_tenant_api_key_tx<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    api_key_hash: &str,
    api_key_preview: &str,
    demo_api_key: &str,
) -> Result<tenant::Model, AppError> {
    let existing = lock_tenant_by_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;
    let mut active = existing.into_active_model();
    active.api_key_hash = Set(api_key_hash.to_owned());
    active.api_key_preview = Set(api_key_preview.to_owned());
    active.demo_api_key = Set(Some(demo_api_key.to_owned()));
    BaseRepository::<Tenant>::update(db, active).await
}
