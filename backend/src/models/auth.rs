use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::models::entities::member;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct MemberSummary {
    pub id: Uuid,
    pub member_code: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub tier: String,
    pub available_points: i64,
    pub locked_points: i64,
    pub lifetime_points: i64,
    pub consent_accepted_at: Option<DateTime<Utc>>,
}

impl From<member::Model> for MemberSummary {
    fn from(m: member::Model) -> Self {
        Self {
            id: m.id,
            member_code: m.member_code,
            full_name: m.full_name,
            phone: m.phone,
            tier: m.tier,
            available_points: m.available_points,
            locked_points: m.locked_points,
            lifetime_points: m.lifetime_points,
            consent_accepted_at: m.consent_accepted_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ZaloTokenResponse {
    pub access_token: Option<String>,
    pub error_name: Option<String>,
    pub error_description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ZaloGraphProfile {
    pub id: Option<String>,
    pub name: Option<String>,
    pub picture: Option<Value>,
    pub error: Option<i64>,
    pub message: Option<String>,
}
