use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct CatalogSkuView {
    pub id: Uuid,
    pub sku_code: String,
    pub barcode: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub image_url: String,
    pub sale_price_vnd: i64,
    pub cost_price_vnd: i64,
    pub unit: String,
    pub bonus_points: i32,
    pub stock_quantity: i32,
    pub low_stock_threshold: i32,
    pub is_low_stock: bool,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PortalSkuView {
    pub id: Uuid,
    pub sku_code: String,
    pub barcode: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub image_url: String,
    pub sale_price_vnd: i64,
    pub cost_price_vnd: i64,
    pub unit: String,
    pub bonus_points: i32,
    pub is_active: bool,
    pub stock_quantity: i32,
    pub low_stock_threshold: i32,
    pub is_low_stock: bool,
    pub chain_stock_quantity: i64,
    pub created_at: DateTime<Utc>,
}
