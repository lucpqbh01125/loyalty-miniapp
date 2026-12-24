use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

use crate::models::entities::{pos_bill, pos_bill_item};

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PosBillView {
    pub id: Uuid,
    pub store_id: Uuid,
    pub bill_number: String,
    pub member_id: Option<Uuid>,
    pub member_name: Option<String>,
    pub member_code: Option<String>,
    pub subtotal_vnd: i64,
    pub discount_vnd: i64,
    pub total_vnd: i64,
    pub payment_method: String,
    pub cash_received_vnd: Option<i64>,
    pub change_due_vnd: Option<i64>,
    pub note: String,
    pub points_earned: i64,
    pub claim_code: Option<String>,
    pub claimable_points: i64,
    pub claim_expires_at: Option<DateTime<Utc>>,
    pub claimed_at: Option<DateTime<Utc>>,
    pub status: String,
    pub refund_reason: Option<String>,
    pub refunded_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PosBillItemView {
    pub bill_id: Uuid,
    pub sku_id: Option<Uuid>,
    pub sku_name: String,
    pub quantity: i32,
    pub unit_price_vnd: i64,
    pub line_total_vnd: i64,
    pub note: String,
}

impl From<pos_bill_item::Model> for PosBillItemView {
    fn from(m: pos_bill_item::Model) -> Self {
        Self {
            bill_id: m.bill_id,
            sku_id: m.sku_id,
            sku_name: m.sku_name,
            quantity: m.quantity,
            unit_price_vnd: m.unit_price_vnd,
            line_total_vnd: m.line_total_vnd,
            note: m.note,
        }
    }
}

#[derive(Debug, FromQueryResult)]
pub struct LockedBillRow {
    pub id: Uuid,
    pub store_id: Uuid,
    pub bill_number: String,
    pub member_id: Option<Uuid>,
    pub total_vnd: i64,
    pub points_earned: i64,
    pub status: String,
}

impl From<pos_bill::Model> for LockedBillRow {
    fn from(m: pos_bill::Model) -> Self {
        Self {
            id: m.id,
            store_id: m.store_id,
            bill_number: m.bill_number,
            member_id: m.member_id,
            total_vnd: m.total_vnd,
            points_earned: m.points_earned,
            status: m.status,
        }
    }
}

#[derive(Debug, FromQueryResult)]
pub struct ClaimableBillRow {
    pub id: Uuid,
    pub bill_number: String,
    pub member_id: Option<Uuid>,
    pub total_vnd: i64,
    pub status: String,
    pub claim_expires_at: Option<DateTime<Utc>>,
    pub claimed_at: Option<DateTime<Utc>>,
}

impl From<pos_bill::Model> for ClaimableBillRow {
    fn from(m: pos_bill::Model) -> Self {
        Self {
            id: m.id,
            bill_number: m.bill_number,
            member_id: m.member_id,
            total_vnd: m.total_vnd,
            status: m.status,
            claim_expires_at: m.claim_expires_at,
            claimed_at: m.claimed_at,
        }
    }
}
