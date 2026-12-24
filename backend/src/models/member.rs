use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

use crate::models::entities::{campaign, member, pos_bill, reward};

#[derive(Debug, FromQueryResult, Serialize)]
pub struct MemberFullRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub member_code: String,
    pub zalo_user_id: Option<String>,
    pub zalo_name: Option<String>,
    pub avatar_url: Option<String>,
    pub phone: Option<String>,
    pub full_name: String,
    pub tier: String,
    pub available_points: i64,
    pub locked_points: i64,
    pub lifetime_points: i64,
    pub total_spent_vnd: i64,
    pub consent_accepted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<member::Model> for MemberFullRow {
    fn from(m: member::Model) -> Self {
        Self {
            id: m.id,
            tenant_id: m.tenant_id,
            member_code: m.member_code,
            zalo_user_id: m.zalo_user_id,
            zalo_name: m.zalo_name,
            avatar_url: m.avatar_url,
            phone: m.phone,
            full_name: m.full_name,
            tier: m.tier,
            available_points: m.available_points,
            locked_points: m.locked_points,
            lifetime_points: m.lifetime_points,
            total_spent_vnd: m.total_spent_vnd,
            consent_accepted_at: m.consent_accepted_at,
            created_at: m.created_at,
        }
    }
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct FeaturedRewardRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: String,
    pub reward_type: String,
    pub discount_vnd: i64,
    pub points_cost: i64,
    pub min_tier: String,
    pub stock_available: i32,
}

impl From<reward::Model> for FeaturedRewardRow {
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
            stock_available: m.stock_total - m.stock_reserved,
        }
    }
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct ActiveCampaignRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: String,
    pub campaign_type: String,
    pub multiplier: Decimal,
    pub bonus_points: i64,
}

impl From<campaign::Model> for ActiveCampaignRow {
    fn from(m: campaign::Model) -> Self {
        Self {
            id: m.id,
            code: m.code,
            name: m.name,
            description: m.description,
            campaign_type: m.campaign_type,
            multiplier: m.multiplier,
            bonus_points: m.bonus_points,
        }
    }
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct MemberVoucherRow {
    pub redemption_id: Uuid,
    pub one_time_code: String,
    pub reward_name: String,
    pub reward_type: String,
    pub discount_vnd: i64,
    pub points_locked: i64,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct MemberBillBrief {
    pub id: Uuid,
    pub bill_number: String,
    pub total_vnd: i64,
    pub points_earned: i64,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl From<pos_bill::Model> for MemberBillBrief {
    fn from(m: pos_bill::Model) -> Self {
        Self {
            id: m.id,
            bill_number: m.bill_number,
            total_vnd: m.total_vnd,
            points_earned: m.points_earned,
            status: m.status,
            created_at: m.created_at,
        }
    }
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct MemberRedemptionBrief {
    pub id: Uuid,
    pub one_time_code: String,
    pub reward_name: String,
    pub points_locked: i64,
    pub status: String,
    pub created_at: DateTime<Utc>,
}
