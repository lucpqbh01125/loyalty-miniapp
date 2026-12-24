use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

use crate::models::entities::pos_shift;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PosShiftRow {
    pub id: Uuid,
    pub store_id: Uuid,
    pub shift_code: String,
    pub cashier_name: String,
    pub status: String,
    pub opening_cash_vnd: i64,
    pub closing_cash_expected_vnd: Option<i64>,
    pub closing_cash_counted_vnd: Option<i64>,
    pub cash_discrepancy_vnd: Option<i64>,
    pub cash_sales_vnd: i64,
    pub qr_sales_vnd: i64,
    pub refund_total_vnd: i64,
    pub bills_count: i32,
    pub points_issued: i64,
    pub note: String,
    pub opened_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}

impl From<pos_shift::Model> for PosShiftRow {
    fn from(m: pos_shift::Model) -> Self {
        Self {
            id: m.id,
            store_id: m.store_id,
            shift_code: m.shift_code,
            cashier_name: m.cashier_name,
            status: m.status,
            opening_cash_vnd: m.opening_cash_vnd,
            closing_cash_expected_vnd: m.closing_cash_expected_vnd,
            closing_cash_counted_vnd: m.closing_cash_counted_vnd,
            cash_discrepancy_vnd: m.cash_discrepancy_vnd,
            cash_sales_vnd: m.cash_sales_vnd,
            qr_sales_vnd: m.qr_sales_vnd,
            refund_total_vnd: m.refund_total_vnd,
            bills_count: m.bills_count,
            points_issued: m.points_issued,
            note: m.note,
            opened_at: m.opened_at,
            closed_at: m.closed_at,
        }
    }
}

#[derive(Debug, FromQueryResult)]
pub struct LiveShiftTotals {
    pub cash_sales_vnd: i64,
    pub qr_sales_vnd: i64,
    pub refund_total_vnd: i64,
    pub bills_count: i64,
    pub points_issued: i64,
}
