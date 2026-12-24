use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sea_orm::FromQueryResult;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::domain::rule_engine::{RoundingMode, RuleConfig};
use crate::domain::tier::TierThresholds;
use crate::models::entities::loyalty_rule;

#[derive(Debug, Clone, FromQueryResult, Serialize)]
pub struct LoyaltyRuleRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub version: i32,
    pub vnd_per_point: i64,
    pub tier_multipliers: Value,
    pub tier_thresholds: Value,
    pub rounding_mode: String,
    pub max_points_per_bill: Option<i64>,
    pub point_expiry_days: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl From<loyalty_rule::Model> for LoyaltyRuleRow {
    fn from(m: loyalty_rule::Model) -> Self {
        Self {
            id: m.id,
            tenant_id: m.tenant_id,
            version: m.version,
            vnd_per_point: m.vnd_per_point,
            tier_multipliers: m.tier_multipliers,
            tier_thresholds: m.tier_thresholds,
            rounding_mode: m.rounding_mode,
            max_points_per_bill: m.max_points_per_bill,
            point_expiry_days: m.point_expiry_days,
            is_active: m.is_active,
            created_at: m.created_at,
        }
    }
}

impl LoyaltyRuleRow {
    pub fn to_rule_config(&self) -> RuleConfig {
        RuleConfig {
            version: self.version,
            vnd_per_point: self.vnd_per_point,
            tier_multipliers: self.tier_multipliers.clone(),
            rounding_mode: RoundingMode::from_db_str(&self.rounding_mode),
            max_points_per_bill: self.max_points_per_bill,
        }
    }

    pub fn to_tier_thresholds(&self) -> TierThresholds {
        TierThresholds::from_json(&self.tier_thresholds)
    }
}

#[derive(Debug, FromQueryResult)]
pub struct MultiplierCampaignRow {
    pub code: String,
    pub name: String,
    pub multiplier: Decimal,
}
