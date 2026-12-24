use chrono::{DateTime, Utc};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbBackend, FromQueryResult, IntoActiveModel, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, Set, Statement,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::pos_shift;
use crate::models::entities::prelude::PosShift;
use crate::models::pos_shift::{LiveShiftTotals, PosShiftRow};
use crate::repositories::base_repository::BaseRepository;

pub async fn compute_live_shift_totals<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    opened_at: DateTime<Utc>,
) -> Result<LiveShiftTotals, AppError> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT
            COALESCE(SUM(CASE WHEN status = 'COMPLETED' AND payment_method = 'CASH' THEN total_vnd ELSE 0 END), 0)::bigint AS cash_sales_vnd,
            COALESCE(SUM(CASE WHEN status = 'COMPLETED' AND payment_method <> 'CASH' THEN total_vnd ELSE 0 END), 0)::bigint AS qr_sales_vnd,
            COALESCE(SUM(CASE WHEN status = 'REFUNDED' THEN total_vnd ELSE 0 END), 0)::bigint AS refund_total_vnd,
            COALESCE(COUNT(*) FILTER (WHERE status = 'COMPLETED'), 0)::bigint AS bills_count,
            COALESCE(SUM(CASE WHEN status = 'COMPLETED' THEN points_earned ELSE 0 END), 0)::bigint AS points_issued
        FROM pos_bills
        WHERE tenant_id = $1 AND store_id = $2 AND created_at >= $3
        "#,
        [tenant_id.into(), store_id.into(), opened_at.into()],
    );
    let totals = LiveShiftTotals::find_by_statement(stmt)
        .one(db)
        .await?
        .unwrap_or(LiveShiftTotals {
            cash_sales_vnd: 0,
            qr_sales_vnd: 0,
            refund_total_vnd: 0,
            bills_count: 0,
            points_issued: 0,
        });
    Ok(totals)
}

pub async fn find_open_shift<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
) -> Result<Option<PosShiftRow>, AppError> {
    let row = BaseRepository::<PosShift>::query_for_tenant(tenant_id)
        .filter(pos_shift::Column::StoreId.eq(store_id))
        .filter(pos_shift::Column::Status.eq("OPEN"))
        .one(db)
        .await?;
    Ok(row.map(PosShiftRow::from))
}

pub async fn find_open_shift_code<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
) -> Result<Option<(Uuid, String)>, AppError> {
    let row = BaseRepository::<PosShift>::query_for_tenant(tenant_id)
        .filter(pos_shift::Column::StoreId.eq(store_id))
        .filter(pos_shift::Column::Status.eq("OPEN"))
        .one(db)
        .await?;
    Ok(row.map(|s| (s.id, s.shift_code)))
}

pub async fn count_shifts<C: ConnectionTrait>(db: &C, tenant_id: Uuid) -> Result<i64, AppError> {
    let count = BaseRepository::<PosShift>::query_for_tenant(tenant_id)
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn insert_open_shift<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    shift_code: &str,
    cashier_name: &str,
    opening_cash_vnd: i64,
    note: &str,
) -> Result<PosShiftRow, AppError> {
    let created = BaseRepository::<PosShift>::create(
        db,
        pos_shift::ActiveModel {
            tenant_id: Set(tenant_id),
            store_id: Set(store_id),
            shift_code: Set(shift_code.to_owned()),
            cashier_name: Set(cashier_name.to_owned()),
            status: Set("OPEN".to_owned()),
            opening_cash_vnd: Set(opening_cash_vnd),
            note: Set(note.to_owned()),
            ..Default::default()
        },
    )
    .await?;
    Ok(PosShiftRow::from(created))
}

pub async fn lock_shift_by_id<C: ConnectionTrait>(
    db: &C,
    shift_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<PosShiftRow>, AppError> {
    let row = BaseRepository::<PosShift>::lock_by_id_scoped(db, tenant_id, shift_id).await?;
    Ok(row.map(PosShiftRow::from))
}

#[allow(clippy::too_many_arguments)]
pub async fn close_shift<C: ConnectionTrait>(
    db: &C,
    shift_id: Uuid,
    expected_cash: i64,
    counted_cash: i64,
    discrepancy: i64,
    cash_sales_vnd: i64,
    qr_sales_vnd: i64,
    refund_total_vnd: i64,
    bills_count: i32,
    points_issued: i64,
    note: &str,
) -> Result<PosShiftRow, AppError> {
    let existing = BaseRepository::<PosShift>::find_by_id(db, shift_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_shift_not_found")))?;
    let mut active = existing.into_active_model();
    active.status = Set("CLOSED".to_owned());
    active.closing_cash_expected_vnd = Set(Some(expected_cash));
    active.closing_cash_counted_vnd = Set(Some(counted_cash));
    active.cash_discrepancy_vnd = Set(Some(discrepancy));
    active.cash_sales_vnd = Set(cash_sales_vnd);
    active.qr_sales_vnd = Set(qr_sales_vnd);
    active.refund_total_vnd = Set(refund_total_vnd);
    active.bills_count = Set(bills_count);
    active.points_issued = Set(points_issued);
    active.note = Set(note.to_owned());
    active.closed_at = Set(Some(Utc::now()));
    let closed = BaseRepository::<PosShift>::update(db, active).await?;
    Ok(PosShiftRow::from(closed))
}

pub async fn list_shifts<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Option<Uuid>,
) -> Result<Vec<PosShiftRow>, AppError> {
    let mut query = BaseRepository::<PosShift>::query_for_tenant(tenant_id);
    if let Some(sid) = store_id {
        query = query.filter(pos_shift::Column::StoreId.eq(sid));
    }
    let rows = query
        .order_by_desc(pos_shift::Column::OpenedAt)
        .order_by_desc(pos_shift::Column::Id)
        .limit(30)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(PosShiftRow::from).collect())
}
