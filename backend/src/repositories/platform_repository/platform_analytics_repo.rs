use chrono::{DateTime, Utc};
use sea_orm::{ConnectionTrait, DbBackend, FromQueryResult, Statement, Value as SeaValue};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::platform::{
    PlatformAuditLogView, PlatformDailyPointRow, PlatformVendorStatRow,
};

pub async fn fetch_platform_7d_chart<C: ConnectionTrait>(
    db: &C,
    start_utc: DateTime<Utc>,
) -> Result<Vec<PlatformDailyPointRow>, AppError> {
    let sql = "WITH days AS ( \
        SELECT generate_series( \
            (NOW() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date - INTERVAL '6 days', \
            (NOW() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date, \
            INTERVAL '1 day' \
        )::date AS d \
    ) \
    SELECT \
        TO_CHAR(days.d, 'DD/MM') AS day, \
        COALESCE(SUM(CASE WHEN ple.points_delta > 0 THEN ple.points_delta ELSE 0 END), 0)::bigint AS points_earned, \
        COALESCE(SUM(CASE WHEN ple.points_delta < 0 THEN ABS(ple.points_delta) ELSE 0 END), 0)::bigint AS points_redeemed \
    FROM days \
    LEFT JOIN point_ledger_entries ple \
        ON ple.created_at >= $1 \
        AND (ple.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date = days.d \
    GROUP BY days.d \
    ORDER BY days.d ASC";

    let stmt = Statement::from_sql_and_values(DbBackend::Postgres, sql, vec![start_utc.into()]);
    Ok(PlatformDailyPointRow::find_by_statement(stmt)
        .all(db)
        .await?)
}

pub async fn fetch_pos_vendor_breakdown<C: ConnectionTrait>(
    db: &C,
) -> Result<Vec<PlatformVendorStatRow>, AppError> {
    let sql = "SELECT \
        vendor, \
        COUNT(*)::bigint AS connectors_count, \
        COUNT(*) FILTER (WHERE is_active = TRUE)::bigint AS active_count, \
        COALESCE(SUM(total_synced_orders), 0)::bigint AS total_synced_orders \
        FROM pos_connectors \
        GROUP BY vendor \
        ORDER BY active_count DESC, total_synced_orders DESC, vendor ASC";

    let stmt = Statement::from_string(DbBackend::Postgres, sql);
    Ok(PlatformVendorStatRow::find_by_statement(stmt)
        .all(db)
        .await?)
}

pub async fn list_cross_tenant_audit_logs<C: ConnectionTrait>(
    db: &C,
    tenant_id: Option<Uuid>,
    actor_role: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<PlatformAuditLogView>, AppError> {
    let mut sql = String::from(
        "SELECT al.id, al.tenant_id, t.code AS tenant_code, t.name AS tenant_name, \
         al.actor_role, al.actor_id, al.action, al.entity_type, al.entity_id, \
         al.reason, al.created_at \
         FROM audit_logs al \
         JOIN tenants t ON t.id = al.tenant_id \
         WHERE 1=1",
    );
    let mut params: Vec<SeaValue> = Vec::new();
    let mut idx = 1usize;

    if let Some(tid) = tenant_id {
        sql.push_str(&format!(" AND al.tenant_id = ${idx}"));
        params.push(tid.into());
        idx += 1;
    }
    if let Some(role) = actor_role {
        sql.push_str(&format!(" AND al.actor_role = ${idx}"));
        params.push(role.to_owned().into());
        idx += 1;
    }
    if let Some(pattern) = search {
        sql.push_str(&format!(
            " AND (al.action ILIKE ${idx} OR al.entity_type ILIKE ${idx} OR al.entity_id ILIKE ${idx} \
             OR al.reason ILIKE ${idx} OR t.code ILIKE ${idx} OR t.name ILIKE ${idx})"
        ));
        params.push(pattern.to_owned().into());
    }
    sql.push_str(" ORDER BY al.created_at DESC, al.id DESC LIMIT 200");

    let stmt = Statement::from_sql_and_values(DbBackend::Postgres, sql, params);
    Ok(PlatformAuditLogView::find_by_statement(stmt)
        .all(db)
        .await?)
}
