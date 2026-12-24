use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

use crate::models::entities::reward;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct RewardView {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: String,
    pub reward_type: String,
    pub discount_vnd: i64,
    pub points_cost: i64,
    pub min_tier: String,
    pub stock_total: i32,
    pub stock_reserved: i32,
    pub stock_available: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl From<reward::Model> for RewardView {
    fn from(m: reward::Model) -> Self {
        Self {
            id: m.id,
            code: m.code,
            name: m.name,
            description: m.description,
            reward_type: m.reward_type,
            discount_vnd: m.discount_vnd,
            points_cost: m.points_cost,
            min_tier: m.min_tier,
            stock_total: m.stock_total,
            stock_reserved: m.stock_reserved,
            stock_available: m.stock_total - m.stock_reserved,
            is_active: m.is_active,
            created_at: m.created_at,
        }
    }
}

#[derive(Debug, FromQueryResult)]
pub struct LockedRewardRow {
    pub id: Uuid,
    pub name: String,
    pub reward_type: String,
    pub discount_vnd: i64,
    pub points_cost: i64,
    pub min_tier: String,
    pub stock_total: i32,
    pub stock_reserved: i32,
    pub is_active: bool,
}

impl From<reward::Model> for LockedRewardRow {
    fn from(m: reward::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            reward_type: m.reward_type,
            discount_vnd: m.discount_vnd,
            points_cost: m.points_cost,
            min_tier: m.min_tier,
            stock_total: m.stock_total,
            stock_reserved: m.stock_reserved,
            is_active: m.is_active,
        }
    }
}
