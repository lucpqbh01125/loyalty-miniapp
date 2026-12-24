use serde_json::{json, Value};

use crate::common::error::AppError;
use crate::common::try_catch::try_service;
use crate::domain::ledger::{reconcile_member_ledger, LedgerRowForReconcile};
use crate::repositories::{platform_repository, point_ledger_repository};
use crate::services::platform_service::dtos::platform_dto::PlatformAuditQuery;
use crate::state::AppState;

pub async fn list_platform_audit_logs(
    state: &AppState,
    query: PlatformAuditQuery,
) -> Result<Value, AppError> {
    try_service("platform_audit_service::list_platform_audit_logs", async {
        let role_filter = query
            .actor_role
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "ALL")
            .map(str::to_uppercase);
        let search_filter = query
            .q
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{s}%"));

        let logs = platform_repository::list_cross_tenant_audit_logs(
            &state.db,
            query.tenant_id,
            role_filter.as_deref(),
            search_filter.as_deref(),
        )
        .await?;
        Ok(json!(logs))
    })
    .await
}

pub async fn reconcile_global_ledgers(state: &AppState) -> Result<Value, AppError> {
    try_service("platform_audit_service::reconcile_global_ledgers", async {
        let tenants = platform_repository::list_all_tenants_basic(&state.db).await?;
        let mut tenant_results = Vec::with_capacity(tenants.len());
        let mut total_members_checked = 0usize;
        let mut total_balanced = 0usize;
        let mut total_discrepancies = 0usize;
        let mut total_circulating_points = 0i64;
        let mut total_locked_points = 0i64;

        for tenant in tenants {
            let members =
                point_ledger_repository::list_members_for_reconcile(&state.db, tenant.id).await?;
            let entries =
                point_ledger_repository::list_raw_ledger_for_reconcile(&state.db, tenant.id)
                    .await?;

            let mut balanced = 0usize;
            let mut discrepancies = 0usize;
            let mut circulating = 0i64;
            let mut locked = 0i64;

            for m in &members {
                circulating += m.available_points;
                locked += m.locked_points;
                let member_rows: Vec<LedgerRowForReconcile> = entries
                    .iter()
                    .filter(|e| e.member_id == m.id)
                    .map(|e| LedgerRowForReconcile {
                        points_delta: e.points_delta,
                        locked_delta: e.locked_delta,
                        balance_after: e.balance_after,
                        locked_after: e.locked_after,
                    })
                    .collect();

                let res =
                    reconcile_member_ledger(&member_rows, m.available_points, m.locked_points);
                if res.is_balanced {
                    balanced += 1;
                } else {
                    discrepancies += 1;
                }
            }

            total_members_checked += members.len();
            total_balanced += balanced;
            total_discrepancies += discrepancies;
            total_circulating_points += circulating;
            total_locked_points += locked;

            tenant_results.push(json!({
                "tenant_id": tenant.id,
                "tenant_code": tenant.code,
                "tenant_name": tenant.name,
                "is_active": tenant.is_active,
                "members_checked": members.len(),
                "balanced_count": balanced,
                "discrepancy_count": discrepancies,
                "circulating_points": circulating,
                "locked_points": locked,
                "is_healthy": discrepancies == 0
            }));
        }

        Ok(json!({
            "is_healthy": total_discrepancies == 0,
            "total_tenants_checked": tenant_results.len(),
            "total_members_checked": total_members_checked,
            "balanced_count": total_balanced,
            "discrepancy_count": total_discrepancies,
            "total_circulating_points": total_circulating_points,
            "total_locked_points": total_locked_points,
            "tenants": tenant_results
        }))
    })
    .await
}
