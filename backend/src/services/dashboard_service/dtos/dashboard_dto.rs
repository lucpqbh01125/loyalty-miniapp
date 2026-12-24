use serde::Serialize;

use crate::models::dashboard::{DailyChartPoint, LowStockAlertRow, StoreBreakdownRow};
use crate::models::ledger::LedgerEntryView;

#[derive(Debug, Serialize)]
pub struct PortalOverviewKpisDto {
    pub total_members: i64,
    pub circulating_points: i64,
    pub locked_points: i64,
    pub confirmed_redemptions: i64,
    pub total_revenue_vnd: i64,
    pub completed_bills: i64,
    pub open_shifts_count: i64,
}

#[derive(Debug, Serialize)]
pub struct PortalOverviewResponseDto {
    pub kpis: PortalOverviewKpisDto,
    pub daily_chart: Vec<DailyChartPoint>,
    pub recent_ledger: Vec<LedgerEntryView>,
    pub low_stock_alerts: Vec<LowStockAlertRow>,
    pub store_breakdown: Vec<StoreBreakdownRow>,
}
