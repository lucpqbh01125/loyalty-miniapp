use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "tenant_app_configs")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub tenant_id: Uuid,
    pub enable_ordering: bool,
    pub enable_delivery: bool,
    pub enable_pickup: bool,
    pub enable_store_locator: bool,
    pub enable_loyalty_checkout: bool,
    pub delivery_fee_default: Decimal,
    pub free_delivery_threshold: Option<Decimal>,
    pub max_delivery_radius_km: f64,
    pub min_order_amount: Decimal,
    #[sea_orm(column_type = "JsonBinary")]
    pub payment_methods: Json,
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
