use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::models::entities::{sku, store, tenant_app_config};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantAppConfigDto {
    pub tenant_id: Uuid,
    pub enable_ordering: bool,
    pub enable_delivery: bool,
    pub enable_pickup: bool,
    pub enable_store_locator: bool,
    pub enable_loyalty_checkout: bool,
    pub delivery_fee_default: rust_decimal::Decimal,
    pub free_delivery_threshold: Option<rust_decimal::Decimal>,
    pub max_delivery_radius_km: f64,
    pub min_order_amount: rust_decimal::Decimal,
    pub payment_methods: Value,
    pub updated_at: DateTime<Utc>,
}

impl From<tenant_app_config::Model> for TenantAppConfigDto {
    fn from(m: tenant_app_config::Model) -> Self {
        Self {
            tenant_id: m.tenant_id,
            enable_ordering: m.enable_ordering,
            enable_delivery: m.enable_delivery,
            enable_pickup: m.enable_pickup,
            enable_store_locator: m.enable_store_locator,
            enable_loyalty_checkout: m.enable_loyalty_checkout,
            delivery_fee_default: m.delivery_fee_default,
            free_delivery_threshold: m.free_delivery_threshold,
            max_delivery_radius_km: m.max_delivery_radius_km,
            min_order_amount: m.min_order_amount,
            payment_methods: m.payment_methods,
            updated_at: m.updated_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateAppConfigRequest {
    pub enable_ordering: Option<bool>,
    pub enable_delivery: Option<bool>,
    pub enable_pickup: Option<bool>,
    pub enable_store_locator: Option<bool>,
    pub enable_loyalty_checkout: Option<bool>,
    pub delivery_fee_default: Option<rust_decimal::Decimal>,
    pub free_delivery_threshold: Option<rust_decimal::Decimal>,
    pub max_delivery_radius_km: Option<f64>,
    pub min_order_amount: Option<rust_decimal::Decimal>,
    pub payment_methods: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct NearestStoresQuery {
    pub lat: Option<f64>,
    pub lng: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct NearestStoreDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub address: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub open_hours: Option<String>,
    pub phone: Option<String>,
    pub distance_km: Option<f64>,
}

impl From<store::Model> for NearestStoreDto {
    fn from(m: store::Model) -> Self {
        Self {
            id: m.id,
            code: m.code,
            name: m.name,
            address: m.address,
            latitude: m.latitude,
            longitude: m.longitude,
            open_hours: m.open_hours,
            phone: m.phone,
            distance_km: None,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateStoreLocationRequest {
    pub address: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub open_hours: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AppCatalogQuery {
    pub store_id: Option<Uuid>,
    pub category: Option<String>,
    pub q: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AppCatalogSkuDto {
    pub id: Uuid,
    pub sku_code: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub image_url: String,
    pub sale_price_vnd: i64,
    pub unit: String,
    pub bonus_points: i32,
    pub stock_quantity: i32,
}

impl AppCatalogSkuDto {
    pub fn from_sku(m: sku::Model, stock_quantity: i32) -> Self {
        Self {
            id: m.id,
            sku_code: m.sku_code,
            name: m.name,
            category: m.category,
            description: m.description,
            image_url: m.image_url,
            sale_price_vnd: m.sale_price_vnd,
            unit: m.unit,
            bonus_points: m.bonus_points,
            stock_quantity,
        }
    }
}
