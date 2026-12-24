use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::domain::ledger::MemberReconcileResult;
use crate::models::entities::{member, point_ledger_entry};

#[derive(Debug, FromQueryResult)]
pub struct LockedMemberBalance {
    pub available_points: i64,
    pub locked_points: i64,
    pub lifetime_points: i64,
    pub total_spent_vnd: i64,
}

impl From<member::Model> for LockedMemberBalance {
    fn from(m: member::Model) -> Self {
        Self {
            available_points: m.available_points,
            locked_points: m.locked_points,
            lifetime_points: m.lifetime_points,
            total_spent_vnd: m.total_spent_vnd,
        }
    }
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct LedgerEntryView {
    pub id: Uuid,
    pub member_id: Uuid,
    pub member_code: String,
    pub member_name: String,
    pub entry_type: String,
    pub points_delta: i64,
    pub locked_delta: i64,
    pub balance_after: i64,
    pub locked_after: i64,
    pub ref_type: String,
    pub ref_id: String,
    pub rule_version: Option<i32>,
    pub calculation_trace: Option<Value>,
    pub reason: String,
    pub actor_role: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromQueryResult)]
pub struct MemberForReconcile {
    pub id: Uuid,
    pub member_code: String,
    pub full_name: String,
    pub available_points: i64,
    pub locked_points: i64,
}

impl From<member::Model> for MemberForReconcile {
    fn from(m: member::Model) -> Self {
        Self {
            id: m.id,
            member_code: m.member_code,
            full_name: m.full_name,
            available_points: m.available_points,
            locked_points: m.locked_points,
        }
    }
}

#[derive(Debug, FromQueryResult)]
pub struct RawLedgerForReconcile {
    pub member_id: Uuid,
    pub points_delta: i64,
    pub locked_delta: i64,
    pub balance_after: i64,
    pub locked_after: i64,
}

impl From<point_ledger_entry::Model> for RawLedgerForReconcile {
    fn from(m: point_ledger_entry::Model) -> Self {
        Self {
            member_id: m.member_id,
            points_delta: m.points_delta,
            locked_delta: m.locked_delta,
            balance_after: m.balance_after,
            locked_after: m.locked_after,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MemberReconcileDetail {
    pub member_id: Uuid,
    pub member_code: String,
    pub full_name: String,
    #[serde(flatten)]
    pub result: MemberReconcileResult,
}
