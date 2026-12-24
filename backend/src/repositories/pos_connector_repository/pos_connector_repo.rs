use chrono::Utc;
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbBackend, EntityTrait, FromQueryResult, IntoActiveModel,
    QueryFilter, QueryOrder, Set, Statement, Value as SeaValue,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::pos_connector;
use crate::models::entities::prelude::PosConnector;
use crate::models::platform::PosConnectorView;
use crate::repositories::base_repository::BaseRepository;

pub async fn seed_default_connectors_tx<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    tenant_code: &str,
    tenant_name: &str,
    default_store_id: Option<Uuid>,
) -> Result<(), AppError> {
    let code_upper = tenant_code.trim().to_uppercase();
    let short_lower: String = tenant_code.trim().to_lowercase().chars().take(4).collect();
    let models = vec![
        pos_connector::ActiveModel {
            tenant_id: Set(tenant_id),
            connector_code: Set(format!("{code_upper}-KIOTVIET-01")),
            vendor: Set("KIOTVIET".to_owned()),
            display_name: Set(format!("{tenant_name} - KiotViet POS")),
            store_id: Set(default_store_id),
            webhook_secret_preview: Set(format!("whsec_kv_{short_lower}••••")),
            sync_bills: Set(true),
            sync_refunds: Set(true),
            sync_members: Set(true),
            is_active: Set(true),
            ..Default::default()
        },
        pos_connector::ActiveModel {
            tenant_id: Set(tenant_id),
            connector_code: Set(format!("{code_upper}-SAPO-01")),
            vendor: Set("SAPO".to_owned()),
            display_name: Set(format!("{tenant_name} - Sapo Omnichannel")),
            store_id: Set(default_store_id),
            webhook_secret_preview: Set(format!("whsec_sp_{short_lower}••••")),
            sync_bills: Set(true),
            sync_refunds: Set(true),
            sync_members: Set(true),
            is_active: Set(true),
            ..Default::default()
        },
    ];

    PosConnector::insert_many(models)
        .on_conflict(
            OnConflict::columns([
                pos_connector::Column::TenantId,
                pos_connector::Column::ConnectorCode,
            ])
            .do_nothing()
            .to_owned(),
        )
        .do_nothing()
        .exec(db)
        .await?;
    Ok(())
}

pub async fn list_connectors<C: ConnectionTrait>(
    db: &C,
    tenant_id: Option<Uuid>,
    vendor: Option<&str>,
) -> Result<Vec<PosConnectorView>, AppError> {
    let mut sql = String::from(
        "SELECT pc.id, pc.tenant_id, t.code AS tenant_code, t.name AS tenant_name, \
         pc.connector_code, pc.vendor, pc.display_name, pc.store_id, \
         s.code AS store_code, s.name AS store_name, pc.webhook_secret_preview, \
         pc.sync_bills, pc.sync_refunds, pc.sync_members, pc.is_active, \
         pc.total_synced_orders, pc.last_synced_at, pc.created_at \
         FROM pos_connectors pc \
         JOIN tenants t ON t.id = pc.tenant_id \
         LEFT JOIN stores s ON s.id = pc.store_id \
         WHERE 1=1",
    );
    let mut params: Vec<SeaValue> = Vec::new();
    let mut idx = 1usize;

    if let Some(tid) = tenant_id {
        sql.push_str(&format!(" AND pc.tenant_id = ${idx}"));
        params.push(tid.into());
        idx += 1;
    }
    if let Some(v) = vendor {
        sql.push_str(&format!(" AND pc.vendor = ${idx}"));
        params.push(v.to_owned().into());
    }
    sql.push_str(" ORDER BY pc.created_at DESC, pc.connector_code ASC");

    let stmt = Statement::from_sql_and_values(DbBackend::Postgres, sql, params);
    Ok(PosConnectorView::find_by_statement(stmt).all(db).await?)
}

pub async fn find_connector_by_id<C: ConnectionTrait>(
    db: &C,
    connector_id: Uuid,
) -> Result<Option<pos_connector::Model>, AppError> {
    BaseRepository::<PosConnector>::find_by_id(db, connector_id).await
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_connector<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    connector_code: &str,
    vendor: &str,
    display_name: &str,
    store_id: Option<Uuid>,
    webhook_secret_preview: &str,
    sync_bills: bool,
    sync_refunds: bool,
    sync_members: bool,
) -> Result<pos_connector::Model, AppError> {
    BaseRepository::<PosConnector>::create(
        db,
        pos_connector::ActiveModel {
            tenant_id: Set(tenant_id),
            connector_code: Set(connector_code.to_owned()),
            vendor: Set(vendor.to_owned()),
            display_name: Set(display_name.to_owned()),
            store_id: Set(store_id),
            webhook_secret_preview: Set(webhook_secret_preview.to_owned()),
            sync_bills: Set(sync_bills),
            sync_refunds: Set(sync_refunds),
            sync_members: Set(sync_members),
            is_active: Set(true),
            ..Default::default()
        },
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_connector<C: ConnectionTrait>(
    db: &C,
    connector_id: Uuid,
    display_name: &str,
    store_id: Option<Uuid>,
    sync_bills: bool,
    sync_refunds: bool,
    sync_members: bool,
    is_active: bool,
) -> Result<pos_connector::Model, AppError> {
    let existing = BaseRepository::<PosConnector>::find_by_id(db, connector_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.platform.connector_not_found")))?;
    let mut active = existing.into_active_model();
    active.display_name = Set(display_name.to_owned());
    active.store_id = Set(store_id);
    active.sync_bills = Set(sync_bills);
    active.sync_refunds = Set(sync_refunds);
    active.sync_members = Set(sync_members);
    active.is_active = Set(is_active);
    BaseRepository::<PosConnector>::update(db, active).await
}

pub async fn toggle_connector<C: ConnectionTrait>(
    db: &C,
    connector_id: Uuid,
) -> Result<pos_connector::Model, AppError> {
    let existing = BaseRepository::<PosConnector>::find_by_id(db, connector_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.platform.connector_not_found")))?;
    let next = !existing.is_active;
    let mut active = existing.into_active_model();
    active.is_active = Set(next);
    BaseRepository::<PosConnector>::update(db, active).await
}

pub async fn resolve_and_record_connector_sync_tx<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    connector_code: Option<&str>,
    pos_vendor: Option<&str>,
) -> Result<Option<String>, AppError> {
    let maybe_connector = if let Some(code) = connector_code.map(str::trim).filter(|s| !s.is_empty())
    {
        BaseRepository::<PosConnector>::query_for_tenant(tenant_id)
            .filter(pos_connector::Column::ConnectorCode.eq(code.to_uppercase()))
            .one(db)
            .await?
    } else if let Some(vendor) = pos_vendor.map(str::trim).filter(|s| !s.is_empty()) {
        BaseRepository::<PosConnector>::query_for_tenant(tenant_id)
            .filter(pos_connector::Column::Vendor.eq(vendor.to_uppercase()))
            .order_by_desc(pos_connector::Column::IsActive)
            .one(db)
            .await?
    } else {
        None
    };

    let Some(conn) = maybe_connector else {
        return Ok(pos_vendor
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|v| format!("POS_{}", v.to_uppercase())));
    };

    if !conn.is_active || !conn.sync_bills {
        return Err(AppError::Forbidden(ts("svc.platform.connector_paused")));
    }

    let vendor_tag = format!("POS_{}", conn.vendor);
    let next_orders = conn.total_synced_orders.saturating_add(1);
    let mut active = conn.into_active_model();
    active.total_synced_orders = Set(next_orders);
    active.last_synced_at = Set(Some(Utc::now()));
    BaseRepository::<PosConnector>::update(db, active).await?;
    Ok(Some(vendor_tag))
}
