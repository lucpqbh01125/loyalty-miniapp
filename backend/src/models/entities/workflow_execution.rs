use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "workflow_executions")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub workflow_id: Uuid,
    pub workflow_code: String,
    pub workflow_name: String,
    pub version_number: i32,
    pub member_id: Option<Uuid>,
    pub member_code: Option<String>,
    pub trigger_type: String,
    pub trigger_event_id: String,
    pub status: String,
    pub current_node_id: Option<String>,
    pub wake_at: Option<DateTimeUtc>,
    pub points_delta: i64,
    pub vouchers_issued: i32,
    pub notifications_sent: i32,
    #[sea_orm(column_type = "JsonBinary")]
    pub context_json: Json,
    #[sea_orm(column_type = "JsonBinary")]
    pub step_logs_json: Json,
    pub error_message: String,
    pub started_at: DateTimeUtc,
    pub finished_at: Option<DateTimeUtc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
