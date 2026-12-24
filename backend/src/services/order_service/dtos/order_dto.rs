use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use super::order_config_dto::{
    AppCatalogQuery, AppCatalogSkuDto, NearestStoreDto, NearestStoresQuery, TenantAppConfigDto,
    UpdateAppConfigRequest, UpdateStoreLocationRequest,
};
use crate::models::entities::{order, order_item};

#[derive(Debug, Deserialize)]
pub struct CreateOrderItemInput {
    pub sku_id: Uuid,
    pub quantity: i32,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderRequest {
    pub store_id: Uuid,
    pub fulfillment_type: String,
    pub items: Vec<CreateOrderItemInput>,
    pub payment_method: Option<String>,
    pub delivery_address: Option<String>,
    pub delivery_lat: Option<f64>,
    pub delivery_lng: Option<f64>,
    pub recipient_name: Option<String>,
    pub recipient_phone: Option<String>,
    pub pickup_time_slot: Option<String>,
    pub points_to_redeem: Option<i32>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OrderItemDto {
    pub id: Uuid,
    pub order_id: Uuid,
    pub sku_id: Uuid,
    pub sku_code: String,
    pub sku_name: String,
    pub quantity: i32,
    pub unit_price: rust_decimal::Decimal,
    pub line_total: rust_decimal::Decimal,
    pub note: String,
    pub image_url: String,
}

impl From<order_item::Model> for OrderItemDto {
    fn from(m: order_item::Model) -> Self {
        Self {
            id: m.id,
            order_id: m.order_id,
            sku_id: m.sku_id,
            sku_code: m.sku_code,
            sku_name: m.sku_name,
            quantity: m.quantity,
            unit_price: m.unit_price,
            line_total: m.line_total,
            note: m.note,
            image_url: m.image_url,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct OrderRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub order_code: String,
    pub member_id: Uuid,
    pub store_id: Uuid,
    pub store_name: String,
    pub fulfillment_type: String,
    pub status: String,
    pub subtotal: rust_decimal::Decimal,
    pub delivery_fee: rust_decimal::Decimal,
    pub discount_amount: rust_decimal::Decimal,
    pub points_redeemed: i32,
    pub points_earned: i64,
    pub total_amount: rust_decimal::Decimal,
    pub payment_method: String,
    pub payment_status: String,
    pub delivery_address: Option<String>,
    pub recipient_name: Option<String>,
    pub recipient_phone: Option<String>,
    pub pickup_time_slot: Option<String>,
    pub pickup_code: Option<String>,
    pub note: Option<String>,
    pub cancel_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl OrderRow {
    pub fn from_model(m: order::Model, store_name: String) -> Self {
        Self {
            id: m.id,
            tenant_id: m.tenant_id,
            order_code: m.order_code,
            member_id: m.member_id,
            store_id: m.store_id,
            store_name,
            fulfillment_type: m.fulfillment_type,
            status: m.status,
            subtotal: m.subtotal,
            delivery_fee: m.delivery_fee,
            discount_amount: m.discount_amount,
            points_redeemed: m.points_redeemed,
            points_earned: m.points_earned,
            total_amount: m.total_amount,
            payment_method: m.payment_method,
            payment_status: m.payment_status,
            delivery_address: m.delivery_address,
            recipient_name: m.recipient_name,
            recipient_phone: m.recipient_phone,
            pickup_time_slot: m.pickup_time_slot,
            pickup_code: m.pickup_code,
            note: m.note,
            cancel_reason: m.cancel_reason,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct OrderWithItemsDto {
    #[serde(flatten)]
    pub order: OrderRow,
    pub items: Vec<OrderItemDto>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOrderStatusRequest {
    pub status: String,
    pub cancel_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CancelOrderRequest {
    pub reason: Option<String>,
}
