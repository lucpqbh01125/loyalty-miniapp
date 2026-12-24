use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

use crate::models::entities::supplier;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct StockInReceiptView {
    pub id: Uuid,
    pub store_id: Uuid,
    pub supplier_name: String,
    pub sku_code: String,
    pub sku_name: String,
    pub quantity: i32,
    pub unit_cost_vnd: i64,
    pub total_cost_vnd: i64,
    pub note: String,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct SupplierView {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub phone: String,
    pub address: String,
}

impl From<supplier::Model> for SupplierView {
    fn from(m: supplier::Model) -> Self {
        Self {
            id: m.id,
            code: m.code,
            name: m.name,
            phone: m.phone,
            address: m.address,
        }
    }
}
