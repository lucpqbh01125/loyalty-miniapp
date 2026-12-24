use chrono::{Duration, Utc};
use serde_json::{json, Value};

use crate::common::error::AppError;
use crate::common::time::{to_vn_date, vn_day_utc_bounds};
use crate::common::try_catch::try_service;
use crate::constants::plans::{PLAN_BASIC, PLAN_BUSINESS, PLAN_ENTERPRISE};
use crate::repositories::platform_repository;
use crate::state::AppState;

pub async fn get_platform_overview(state: &AppState) -> Result<Value, AppError> {
    try_service("platform_overview_service::get_platform_overview", async {
        let tenants = platform_repository::list_all_tenants_summary(&state.db).await?;
        let vendors = platform_repository::fetch_pos_vendor_breakdown(&state.db).await?;

        let today_vn = to_vn_date(Utc::now());
        let start_day = today_vn - Duration::days(6);
        let (start_utc, _) = vn_day_utc_bounds(start_day);
        let daily_chart =
            platform_repository::fetch_platform_7d_chart(&state.db, start_utc).await?;

        let total_tenants = tenants.len() as i64;
        let active_tenants = tenants.iter().filter(|t| t.is_active).count() as i64;
        let suspended_tenants = total_tenants - active_tenants;

        let total_stores: i64 = tenants.iter().map(|t| t.stores_count).sum();
        let active_stores: i64 = tenants.iter().map(|t| t.active_stores_count).sum();
        let total_members: i64 = tenants.iter().map(|t| t.members_count).sum();
        let total_bills: i64 = tenants.iter().map(|t| t.completed_bills_count).sum();
        let total_revenue_vnd: i64 = tenants.iter().map(|t| t.revenue_vnd).sum();
        let total_circulating_points: i64 = tenants.iter().map(|t| t.circulating_points).sum();
        let total_active_connectors: i64 = tenants.iter().map(|t| t.pos_connectors_count).sum();
        let total_synced_pos_orders: i64 = tenants.iter().map(|t| t.synced_pos_orders).sum();

        let basic_count = tenants.iter().filter(|t| t.saas_plan == PLAN_BASIC).count() as i64;
        let business_count = tenants
            .iter()
            .filter(|t| t.saas_plan == PLAN_BUSINESS)
            .count() as i64;
        let enterprise_count = tenants
            .iter()
            .filter(|t| t.saas_plan == PLAN_ENTERPRISE)
            .count() as i64;

        Ok(json!({
            "kpis": {
                "total_tenants": total_tenants,
                "active_tenants": active_tenants,
                "suspended_tenants": suspended_tenants,
                "total_stores": total_stores,
                "active_stores": active_stores,
                "total_members": total_members,
                "total_completed_bills": total_bills,
                "total_revenue_vnd": total_revenue_vnd,
                "total_circulating_points": total_circulating_points,
                "active_pos_connectors": total_active_connectors,
                "total_synced_pos_orders": total_synced_pos_orders
            },
            "plan_distribution": [
                { "plan": PLAN_BASIC, "count": basic_count },
                { "plan": PLAN_BUSINESS, "count": business_count },
                { "plan": PLAN_ENTERPRISE, "count": enterprise_count }
            ],
            "vendor_breakdown": vendors,
            "daily_chart": daily_chart,
            "tenants": tenants
        }))
    })
    .await
}
