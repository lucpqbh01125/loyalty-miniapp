use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "pos_connectors")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub connector_code: String,
    pub vendor: String,
    pub display_name: String,
    pub store_id: Option<Uuid>,
    pub webhook_secret_preview: String,
    pub sync_bills: bool,
    pub sync_refunds: bool,
    pub sync_members: bool,
    pub is_active: bool,
    pub total_synced_orders: i64,
    pub last_synced_at: Option<DateTimeUtc>,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
