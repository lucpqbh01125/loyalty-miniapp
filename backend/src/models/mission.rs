use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

use crate::models::entities::loyalty_mission;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct MissionRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: String,
    pub mission_type: String,
    pub reward_points: i64,
    pub max_claims_per_member: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

impl From<loyalty_mission::Model> for MissionRow {
    fn from(m: loyalty_mission::Model) -> Self {
        Self {
            id: m.id,
            code: m.code,
            name: m.name,
            description: m.description,
            mission_type: m.mission_type,
            reward_points: m.reward_points,
            max_claims_per_member: m.max_claims_per_member,
            is_active: m.is_active,
            created_at: m.created_at,
        }
    }
}
