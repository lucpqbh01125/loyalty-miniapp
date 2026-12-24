use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "tenants")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(unique)]
    pub code: String,
    pub name: String,
    pub saas_plan: String,
    #[sea_orm(column_type = "JsonBinary")]
    pub whitelabel_config: Json,
    pub api_key_hash: String,
    pub api_key_preview: String,
    pub demo_api_key: Option<String>,
    pub is_active: bool,
    pub max_stores_override: Option<i32>,
    pub open_api_enabled: bool,
    pub contract_note: String,
    pub contact_email: String,
    pub expires_at: Option<DateTimeUtc>,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
