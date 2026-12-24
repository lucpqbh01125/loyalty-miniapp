use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "workflows")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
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
    #[sea_orm(column_type = "JsonBinary")]
    pub draft_definition: Json,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub published_definition: Option<Json>,
    pub total_runs: i64,
    pub success_runs: i64,
    pub failed_runs: i64,
    pub last_run_at: Option<DateTimeUtc>,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
