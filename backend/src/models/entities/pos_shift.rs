use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "pos_shifts")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub store_id: Uuid,
    pub shift_code: String,
    pub cashier_name: String,
    pub status: String,
    pub opening_cash_vnd: i64,
    pub closing_cash_expected_vnd: Option<i64>,
    pub closing_cash_counted_vnd: Option<i64>,
    pub cash_discrepancy_vnd: Option<i64>,
    pub cash_sales_vnd: i64,
    pub qr_sales_vnd: i64,
    pub refund_total_vnd: i64,
    pub bills_count: i32,
    pub points_issued: i64,
    pub note: String,
    pub opened_at: DateTimeUtc,
    pub closed_at: Option<DateTimeUtc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
