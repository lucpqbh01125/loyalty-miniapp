use sea_orm::{
    ColumnTrait, ConnectionTrait, DbBackend, FromQueryResult, QueryFilter, Set, Statement,
    Value as SeaValue,
};
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{PosConnector, PosWebhookLog};
use crate::models::entities::{pos_connector, pos_webhook_log};
use crate::models::platform::PosWebhookLogView;
use crate::repositories::base_repository::BaseRepository;

pub async fn find_connector_by_tenant_and_code<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    connector_code: &str,
) -> Result<Option<pos_connector::Model>, AppError> {
    Ok(BaseRepository::<PosConnector>::query_for_tenant(tenant_id)
        .filter(pos_connector::Column::ConnectorCode.eq(connector_code.trim().to_uppercase()))
        .one(db)
        .await?)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_webhook_log<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    connector_id: Option<Uuid>,
    connector_code: &str,
    vendor: &str,
    event_type: &str,
    external_order_id: &str,
    member_phone: Option<&str>,
    member_code: Option<&str>,
    amount_vnd: i64,
    points_delta: i64,
    process_status: &str,
    error_message: &str,
    raw_payload: &Value,
    normalized_payload: &Value,
) -> Result<pos_webhook_log::Model, AppError> {
    BaseRepository::<PosWebhookLog>::create(
        db,
        pos_webhook_log::ActiveModel {
            tenant_id: Set(tenant_id),
            connector_id: Set(connector_id),
            connector_code: Set(connector_code.to_owned()),
            vendor: Set(vendor.to_owned()),
            event_type: Set(event_type.to_owned()),
            external_order_id: Set(external_order_id.to_owned()),
            member_phone: Set(member_phone.map(ToOwned::to_owned)),
            member_code: Set(member_code.map(ToOwned::to_owned)),
            amount_vnd: Set(amount_vnd),
            points_delta: Set(points_delta),
            process_status: Set(process_status.to_owned()),
            error_message: Set(error_message.to_owned()),
            raw_payload: Set(raw_payload.clone()),
            normalized_payload: Set(normalized_payload.clone()),
            ..Default::default()
        },
    )
    .await
}

pub async fn list_webhook_logs<C: ConnectionTrait>(
    db: &C,
    tenant_id: Option<Uuid>,
    vendor: Option<&str>,
    limit: i64,
) -> Result<Vec<PosWebhookLogView>, AppError> {
    let mut sql = String::from(
        "SELECT wl.id, wl.tenant_id, t.code AS tenant_code, t.name AS tenant_name, \
         wl.connector_id, wl.connector_code, wl.vendor, wl.event_type, \
         wl.external_order_id, wl.member_phone, wl.member_code, wl.amount_vnd, \
         wl.points_delta, wl.process_status, wl.error_message, \
         wl.raw_payload, wl.normalized_payload, wl.created_at \
         FROM pos_webhook_logs wl \
         JOIN tenants t ON t.id = wl.tenant_id \
         WHERE 1=1",
    );
    let mut params: Vec<SeaValue> = Vec::new();
    let mut idx = 1usize;

    if let Some(tid) = tenant_id {
        sql.push_str(&format!(" AND wl.tenant_id = ${idx}"));
        params.push(tid.into());
        idx += 1;
    }
    if let Some(v) = vendor {
        sql.push_str(&format!(" AND wl.vendor = ${idx}"));
        params.push(v.to_owned().into());
        idx += 1;
    }
    sql.push_str(&format!(
        " ORDER BY wl.created_at DESC, wl.id DESC LIMIT ${idx}"
    ));
    params.push(limit.clamp(1, 200).into());

    let stmt = Statement::from_sql_and_values(DbBackend::Postgres, sql, params);
    Ok(PosWebhookLogView::find_by_statement(stmt).all(db).await?)
}
