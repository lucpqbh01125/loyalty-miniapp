use sea_orm::{
    ColumnTrait, ConnectionTrait, DbBackend, FromQueryResult, JoinType, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, RelationTrait, Statement,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::dashboard::{DailyChartPoint, LowStockAlertRow, StoreBreakdownRow};
use crate::models::entities::prelude::{PointLedgerEntry, PosShift, Redemption};
use crate::models::entities::{member, point_ledger_entry, pos_shift, redemption};
use crate::models::ledger::LedgerEntryView;
use crate::repositories::base_repository::BaseRepository;

#[derive(Debug, FromQueryResult)]
struct MemberKpiRow {
    total_members: i64,
    circulating_points: i64,
    locked_points: i64,
}

#[derive(Debug, FromQueryResult)]
struct BillKpiRow {
    total_revenue_vnd: i64,
    completed_bills: i64,
}

pub async fn fetch_member_kpis<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<(i64, i64, i64), AppError> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT COUNT(*)::bigint AS total_members,
               COALESCE(SUM(available_points), 0)::bigint AS circulating_points,
               COALESCE(SUM(locked_points), 0)::bigint AS locked_points
        FROM members
        WHERE tenant_id = $1 AND merged_into_member_id IS NULL
        "#,
        [tenant_id.into()],
    );
    let row = MemberKpiRow::find_by_statement(stmt)
        .one(db)
        .await?
        .unwrap_or(MemberKpiRow {
            total_members: 0,
            circulating_points: 0,
            locked_points: 0,
        });
    Ok((
        row.total_members,
        row.circulating_points,
        row.locked_points,
    ))
}

pub async fn fetch_confirmed_redemptions_count<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<i64, AppError> {
    let count = BaseRepository::<Redemption>::query_for_tenant(tenant_id)
        .filter(redemption::Column::Status.eq("CONFIRMED"))
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn fetch_bill_kpis<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<(i64, i64), AppError> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT COALESCE(SUM(total_vnd), 0)::bigint AS total_revenue_vnd,
               COUNT(*)::bigint AS completed_bills
        FROM pos_bills
        WHERE tenant_id = $1 AND status = 'COMPLETED'
        "#,
        [tenant_id.into()],
    );
    let row = BillKpiRow::find_by_statement(stmt)
        .one(db)
        .await?
        .unwrap_or(BillKpiRow {
            total_revenue_vnd: 0,
            completed_bills: 0,
        });
    Ok((row.total_revenue_vnd, row.completed_bills))
}

pub async fn fetch_daily_chart<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<DailyChartPoint>, AppError> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        WITH days AS (
            SELECT generate_series(CURRENT_DATE - INTERVAL '6 days', CURRENT_DATE, INTERVAL '1 day')::date AS d
        )
        SELECT to_char(days.d, 'DD/MM') AS day,
               COALESCE(SUM(CASE WHEN l.points_delta > 0 AND l.entry_type IN ('EARN_BILL', 'WELCOME_BONUS', 'MISSION_REWARD', 'REFERRAL_BONUS', 'MANUAL_ADJUST') THEN l.points_delta ELSE 0 END), 0)::bigint AS points_earned,
               COALESCE(SUM(CASE WHEN l.entry_type = 'REDEEM_COMMIT' THEN ABS(l.locked_delta) ELSE 0 END), 0)::bigint AS points_redeemed
        FROM days
        LEFT JOIN point_ledger_entries l
          ON l.tenant_id = $1 AND l.created_at::date = days.d
        GROUP BY days.d
        ORDER BY days.d ASC
        "#,
        [tenant_id.into()],
    );
    Ok(DailyChartPoint::find_by_statement(stmt).all(db).await?)
}

pub async fn fetch_recent_ledger<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<LedgerEntryView>, AppError> {
    let rows = BaseRepository::<PointLedgerEntry>::query_for_tenant(tenant_id)
        .join(
            JoinType::InnerJoin,
            point_ledger_entry::Relation::Member.def(),
        )
        .select_only()
        .column(point_ledger_entry::Column::Id)
        .column(point_ledger_entry::Column::MemberId)
        .column(member::Column::MemberCode)
        .column_as(member::Column::FullName, "member_name")
        .column(point_ledger_entry::Column::EntryType)
        .column(point_ledger_entry::Column::PointsDelta)
        .column(point_ledger_entry::Column::LockedDelta)
        .column(point_ledger_entry::Column::BalanceAfter)
        .column(point_ledger_entry::Column::LockedAfter)
        .column(point_ledger_entry::Column::RefType)
        .column(point_ledger_entry::Column::RefId)
        .column(point_ledger_entry::Column::RuleVersion)
        .column(point_ledger_entry::Column::CalculationTrace)
        .column(point_ledger_entry::Column::Reason)
        .column(point_ledger_entry::Column::ActorRole)
        .column(point_ledger_entry::Column::ExpiresAt)
        .column(point_ledger_entry::Column::CreatedAt)
        .order_by_desc(point_ledger_entry::Column::CreatedAt)
        .order_by_desc(point_ledger_entry::Column::Id)
        .limit(8)
        .into_model::<LedgerEntryView>()
        .all(db)
        .await?;
    Ok(rows)
}

pub async fn fetch_low_stock_alerts<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<LowStockAlertRow>, AppError> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT 'REWARD'::text AS kind, code, name, (stock_total - stock_reserved) AS remaining
        FROM rewards
        WHERE tenant_id = $1 AND is_active = TRUE AND (stock_total - stock_reserved) <= 10
        UNION ALL
        SELECT 'SKU'::text AS kind, s.sku_code AS code, s.name, inv.quantity AS remaining
        FROM store_inventories inv
        JOIN skus s ON s.id = inv.sku_id
        WHERE inv.tenant_id = $1 AND inv.quantity <= inv.low_stock_threshold
        ORDER BY remaining ASC
        LIMIT 10
        "#,
        [tenant_id.into()],
    );
    Ok(LowStockAlertRow::find_by_statement(stmt).all(db).await?)
}

pub async fn fetch_store_breakdown<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<StoreBreakdownRow>, AppError> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT st.id AS store_id,
               st.code AS store_code,
               st.name AS store_name,
               COALESCE(COUNT(b.id) FILTER (WHERE b.status = 'COMPLETED'), 0)::bigint AS completed_bills,
               COALESCE(SUM(b.total_vnd) FILTER (WHERE b.status = 'COMPLETED'), 0)::bigint AS revenue_vnd,
               COALESCE(SUM(b.points_earned) FILTER (WHERE b.status = 'COMPLETED'), 0)::bigint AS points_earned
        FROM stores st
        LEFT JOIN pos_bills b ON b.store_id = st.id AND b.tenant_id = $1
        WHERE st.tenant_id = $1 AND st.is_active = TRUE
        GROUP BY st.id, st.code, st.name
        ORDER BY revenue_vnd DESC, st.name ASC
        "#,
        [tenant_id.into()],
    );
    Ok(StoreBreakdownRow::find_by_statement(stmt).all(db).await?)
}

pub async fn fetch_open_shifts_count<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<i64, AppError> {
    let count = BaseRepository::<PosShift>::query_for_tenant(tenant_id)
        .filter(pos_shift::Column::Status.eq("OPEN"))
        .count(db)
        .await?;
    Ok(count as i64)
}
