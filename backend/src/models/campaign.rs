use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sea_orm::FromQueryResult;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::models::entities::campaign;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct CampaignView {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: String,
    pub campaign_type: String,
    pub multiplier: Decimal,
    pub bonus_points: i64,
    pub conditions: Value,
    pub is_active: bool,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<campaign::Model> for CampaignView {
    fn from(m: campaign::Model) -> Self {
        Self {
            id: m.id,
            code: m.code,
            name: m.name,
            description: m.description,
            campaign_type: m.campaign_type,
            multiplier: m.multiplier,
            bonus_points: m.bonus_points,
            conditions: m.conditions,
            is_active: m.is_active,
            starts_at: m.starts_at,
            ends_at: m.ends_at,
            created_at: m.created_at,
        }
    }
}
