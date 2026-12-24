use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "pos_webhook_logs")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub connector_id: Option<Uuid>,
    pub connector_code: String,
    pub vendor: String,
    pub event_type: String,
    pub external_order_id: String,
    pub member_phone: Option<String>,
    pub member_code: Option<String>,
    pub amount_vnd: i64,
    pub points_delta: i64,
    pub process_status: String,
    pub error_message: String,
    #[sea_orm(column_type = "JsonBinary")]
    pub raw_payload: Json,
    #[sea_orm(column_type = "JsonBinary")]
    pub normalized_payload: Json,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
