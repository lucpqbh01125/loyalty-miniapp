use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "loyalty_rules")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub version: i32,
    pub vnd_per_point: i64,
    #[sea_orm(column_type = "JsonBinary")]
    pub tier_multipliers: Json,
    #[sea_orm(column_type = "JsonBinary")]
    pub tier_thresholds: Json,
    pub rounding_mode: String,
    pub max_points_per_bill: Option<i64>,
    pub point_expiry_days: i32,
    pub is_active: bool,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
