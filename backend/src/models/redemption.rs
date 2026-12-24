use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

use crate::models::entities::redemption;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct WalletItemView {
    pub id: Uuid,
    pub one_time_code: String,
    pub reward_id: Uuid,
    pub reward_name: String,
    pub reward_type: String,
    pub discount_vnd: i64,
    pub points_locked: i64,
    pub status: String,
    pub expires_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromQueryResult)]
pub struct LockedRedemptionRow {
    pub id: Uuid,
    pub member_id: Uuid,
    pub reward_id: Uuid,
    pub one_time_code: String,
    pub points_locked: i64,
    pub status: String,
    pub expires_at: DateTime<Utc>,
}

impl From<redemption::Model> for LockedRedemptionRow {
    fn from(m: redemption::Model) -> Self {
        Self {
            id: m.id,
            member_id: m.member_id,
            reward_id: m.reward_id,
            one_time_code: m.one_time_code,
            points_locked: m.points_locked,
            status: m.status,
            expires_at: m.expires_at,
        }
    }
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PendingRedemptionPosView {
    pub id: Uuid,
    pub one_time_code: String,
    pub member_id: Uuid,
    pub member_code: String,
    pub member_name: String,
    pub member_tier: String,
    pub reward_id: Uuid,
    pub reward_name: String,
    pub reward_type: String,
    pub discount_vnd: i64,
    pub points_locked: i64,
    pub status: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromQueryResult)]
pub struct ExpiredCandidate {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub member_id: Uuid,
    pub reward_id: Uuid,
    pub one_time_code: String,
    pub points_locked: i64,
}

impl From<redemption::Model> for ExpiredCandidate {
    fn from(m: redemption::Model) -> Self {
        Self {
            id: m.id,
            tenant_id: m.tenant_id,
            member_id: m.member_id,
            reward_id: m.reward_id,
            one_time_code: m.one_time_code,
            points_locked: m.points_locked,
        }
    }
}
