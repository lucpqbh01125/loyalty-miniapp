use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowVersionView {
    pub id: Uuid,
    pub version_number: i32,
    pub trigger_type: String,
    pub published_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDetailView {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub code: String,
    pub name: String,
    pub description: String,
    pub trigger_type: String,
    pub status: String,
    pub execution_priority: i32,
    pub stacking_mode: String,
    pub exclusivity_group: Option<String>,
    pub re_entry_policy: String,
    pub cooldown_days: i32,
    pub current_version: i32,
    pub draft_definition: Value,
    pub published_definition: Option<Value>,
    pub total_runs: i64,
    pub success_runs: i64,
    pub failed_runs: i64,
    pub last_run_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub versions: Vec<WorkflowVersionView>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromQueryResult)]
pub struct PlatformWorkflowItemView {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub tenant_code: String,
    pub tenant_name: String,
    pub code: String,
    pub name: String,
    pub trigger_type: String,
    pub status: String,
    pub current_version: i32,
    pub total_runs: i64,
    pub success_runs: i64,
    pub failed_runs: i64,
    pub last_run_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromQueryResult)]
pub struct MemberWorkflowSnapshot {
    pub id: Uuid,
    pub member_code: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub tier: String,
    pub available_points: i64,
    pub lifetime_points: i64,
    pub total_spent_vnd: i64,
    pub has_referrer: bool,
    pub orders_count: i64,
    pub inactive_days: i64,
}
