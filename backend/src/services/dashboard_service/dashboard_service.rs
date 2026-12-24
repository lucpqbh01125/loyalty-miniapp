use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::try_catch::try_service;
use crate::repositories::dashboard_repository;
use crate::services::dashboard_service::dtos::dashboard_dto::{
    PortalOverviewKpisDto, PortalOverviewResponseDto,
};
use crate::state::AppState;

pub async fn get_portal_overview(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<PortalOverviewResponseDto, AppError> {
    try_service("dashboard_service::get_portal_overview", async {
        let (total_members, circulating_points, locked_points) =
            dashboard_repository::fetch_member_kpis(&state.db, tenant_id).await?;
        let confirmed_redemptions =
            dashboard_repository::fetch_confirmed_redemptions_count(&state.db, tenant_id).await?;
        let (total_revenue_vnd, completed_bills) =
            dashboard_repository::fetch_bill_kpis(&state.db, tenant_id).await?;
        let daily_chart = dashboard_repository::fetch_daily_chart(&state.db, tenant_id).await?;
        let recent_ledger = dashboard_repository::fetch_recent_ledger(&state.db, tenant_id).await?;
        let low_stock_alerts =
            dashboard_repository::fetch_low_stock_alerts(&state.db, tenant_id).await?;
        let store_breakdown =
            dashboard_repository::fetch_store_breakdown(&state.db, tenant_id).await?;
        let open_shifts_count =
            dashboard_repository::fetch_open_shifts_count(&state.db, tenant_id).await?;

        Ok(PortalOverviewResponseDto {
            kpis: PortalOverviewKpisDto {
                total_members,
                circulating_points,
                locked_points,
                confirmed_redemptions,
                total_revenue_vnd,
                completed_bills,
                open_shifts_count,
            },
            daily_chart,
            recent_ledger,
            low_stock_alerts,
            store_breakdown,
        })
    })
    .await
}
