use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::models::entities::audit_log;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct AuditLogView {
    pub id: Uuid,
    pub actor_role: String,
    pub actor_id: String,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub reason: String,
    pub before_json: Option<Value>,
    pub after_json: Option<Value>,
    pub created_at: DateTime<Utc>,
}

impl From<audit_log::Model> for AuditLogView {
    fn from(m: audit_log::Model) -> Self {
        Self {
            id: m.id,
            actor_role: m.actor_role,
            actor_id: m.actor_id,
            action: m.action,
            entity_type: m.entity_type,
            entity_id: m.entity_id,
            reason: m.reason,
            before_json: m.before_json,
            after_json: m.after_json,
            created_at: m.created_at,
        }
    }
}
