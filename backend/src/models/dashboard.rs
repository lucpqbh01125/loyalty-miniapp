use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct DailyChartPoint {
    pub day: String,
    pub points_earned: i64,
    pub points_redeemed: i64,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct LowStockAlertRow {
    pub kind: String,
    pub code: String,
    pub name: String,
    pub remaining: i32,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct StoreBreakdownRow {
    pub store_id: Uuid,
    pub store_code: String,
    pub store_name: String,
    pub completed_bills: i64,
    pub revenue_vnd: i64,
    pub points_earned: i64,
}
