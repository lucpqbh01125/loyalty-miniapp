use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::models::entities::{order, order_item};
use crate::repositories::order_repository::{order_config_repo, order_crud_repo};
use crate::services::order_service::dtos::order_dto::{
    CreateOrderRequest, OrderItemDto, OrderRow, OrderWithItemsDto,
};
use crate::services::order_service::order_config_service::haversine_km;
use crate::services::order_service::order_loyalty_helper::redeem_order_points;
use crate::state::AppState;

pub async fn create_app_order(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
    payload: CreateOrderRequest,
) -> Result<OrderWithItemsDto, AppError> {
    try_service("order_create_service::create_app_order", async move {
        let cfg = order_config_repo::ensure_app_config(&state.db, tenant_id).await?;
        if !cfg.enable_ordering {
            return Err(AppError::BadRequest("Ordering is currently disabled".into()));
        }
        let fulfillment = payload.fulfillment_type.trim().to_uppercase();
        if fulfillment == "DELIVERY" && !cfg.enable_delivery {
            return Err(AppError::BadRequest("Delivery is currently disabled".into()));
        }
        if fulfillment == "PICKUP" && !cfg.enable_pickup {
            return Err(AppError::BadRequest("Store pickup is currently disabled".into()));
        }
        if fulfillment != "DELIVERY" && fulfillment != "PICKUP" {
            return Err(AppError::BadRequest("Invalid fulfillment_type".into()));
        }
        if payload.items.is_empty() {
            return Err(AppError::BadRequest("Order must contain at least one item".into()));
        }
        if fulfillment == "DELIVERY" {
            if payload.delivery_address.as_deref().map(str::trim).unwrap_or("").is_empty() {
                return Err(AppError::BadRequest(ts("svc.order.delivery_address_required")));
            }
            if payload.recipient_phone.as_deref().map(str::trim).unwrap_or("").is_empty() {
                return Err(AppError::BadRequest(ts("svc.order.recipient_phone_required")));
            }
        }

        let tx = state
            .db
            .begin()
            .await
            .map_err(|e| AppError::Internal(format!("Failed to start transaction: {e}")))?;

        let store = order_config_repo::find_active_store(&tx, tenant_id, payload.store_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Store not found".into()))?;

        if fulfillment == "DELIVERY" {
            if let (Some(dlat), Some(dlng), Some(slat), Some(slng)) = (
                payload.delivery_lat,
                payload.delivery_lng,
                store.latitude,
                store.longitude,
            ) {
                let dist = haversine_km(dlat, dlng, slat, slng);
                if dist > cfg.max_delivery_radius_km {
                    return Err(AppError::BadRequest(format!(
                        "Delivery address is {dist} km away, exceeding max radius of {} km",
                        cfg.max_delivery_radius_km
                    )));
                }
            }
        }

        let mut subtotal_vnd: i64 = 0;
        let mut resolved_items = Vec::with_capacity(payload.items.len());
        for item in &payload.items {
            if item.quantity <= 0 {
                return Err(AppError::BadRequest("Quantity must be positive".into()));
            }
            let sku = order_crud_repo::find_active_sku(&tx, tenant_id, item.sku_id)
                .await?
                .ok_or_else(|| AppError::NotFound("SKU not found or inactive".into()))?;

            let inv = order_crud_repo::lock_store_inventory(&tx, tenant_id, store.id, sku.id)
                .await?;
            let available_qty = inv.as_ref().map(|i| i.quantity).unwrap_or(0);
            if available_qty < item.quantity {
                return Err(AppError::Conflict(format!(
                    "Insufficient stock for {}: available {available_qty}, requested {}",
                    sku.name, item.quantity
                )));
            }
            if let Some(inv_model) = inv {
                order_crud_repo::update_inventory_quantity(
                    &tx,
                    inv_model,
                    available_qty - item.quantity,
                )
                .await?;
            }

            let line_total_vnd = sku.sale_price_vnd * i64::from(item.quantity);
            subtotal_vnd += line_total_vnd;
            resolved_items.push((
                sku.id,
                sku.sku_code,
                sku.name,
                item.quantity,
                sku.sale_price_vnd,
                line_total_vnd,
                item.note.as_deref().unwrap_or("").trim().to_string(),
                sku.image_url,
            ));
        }

        let subtotal = Decimal::from(subtotal_vnd);
        if subtotal < cfg.min_order_amount {
            return Err(AppError::BadRequest("Order amount is below minimum".into()));
        }
        let delivery_fee = if fulfillment == "DELIVERY" {
            match cfg.free_delivery_threshold {
                Some(th) if subtotal >= th => Decimal::ZERO,
                _ => cfg.delivery_fee_default,
            }
        } else {
            Decimal::ZERO
        };

        let gross_total = subtotal + delivery_fee;
        let requested_points = if cfg.enable_loyalty_checkout {
            payload.points_to_redeem.unwrap_or(0).max(0)
        } else {
            0
        };

        let order_id = Uuid::new_v4();
        let order_code = format!("ORD-{}", order_id.to_string()[..8].to_uppercase());
        let pickup_code = (fulfillment == "PICKUP")
            .then(|| format!("PK-{}", Uuid::new_v4().to_string()[..6].to_uppercase()));

        let (points_redeemed, discount_amount) = redeem_order_points(
            &tx,
            tenant_id,
            member_id,
            order_id,
            &order_code,
            requested_points,
            gross_total,
        )
        .await?;

        let total_amount = (gross_total - discount_amount).max(Decimal::ZERO);
        let now = Utc::now();
        let created_order = order_crud_repo::insert_order(
            &tx,
            order::ActiveModel {
                id: Set(order_id),
                tenant_id: Set(tenant_id),
                order_code: Set(order_code.clone()),
                member_id: Set(member_id),
                store_id: Set(store.id),
                fulfillment_type: Set(fulfillment),
                status: Set("PENDING".to_owned()),
                subtotal: Set(subtotal),
                delivery_fee: Set(delivery_fee),
                discount_amount: Set(discount_amount),
                points_redeemed: Set(points_redeemed),
                points_earned: Set(0),
                total_amount: Set(total_amount),
                payment_method: Set(payload.payment_method.unwrap_or_else(|| "COD".to_string())),
                payment_status: Set("UNPAID".to_owned()),
                delivery_address: Set(payload.delivery_address),
                delivery_lat: Set(payload.delivery_lat),
                delivery_lng: Set(payload.delivery_lng),
                recipient_name: Set(payload.recipient_name),
                recipient_phone: Set(payload.recipient_phone),
                pickup_time_slot: Set(payload.pickup_time_slot),
                pickup_code: Set(pickup_code.clone()),
                note: Set(payload.note),
                cancel_reason: Set(None),
                created_at: Set(now),
                updated_at: Set(now),
            },
        )
        .await?;

        let mut inserted_items = Vec::with_capacity(resolved_items.len());
        for (sku_id, sku_code, sku_name, qty, unit_vnd, line_vnd, item_note, image_url) in
            resolved_items
        {
            let created_item = order_crud_repo::insert_order_item(
                &tx,
                order_item::ActiveModel {
                    id: Set(Uuid::new_v4()),
                    order_id: Set(order_id),
                    sku_id: Set(sku_id),
                    sku_code: Set(sku_code),
                    sku_name: Set(sku_name),
                    quantity: Set(qty),
                    unit_price: Set(Decimal::from(unit_vnd)),
                    line_total: Set(Decimal::from(line_vnd)),
                    note: Set(item_note),
                    image_url: Set(image_url),
                },
            )
            .await?;
            inserted_items.push(OrderItemDto::from(created_item));
        }

        tx.commit()
            .await
            .map_err(|e| AppError::Internal(format!("Failed to commit order: {e}")))?;

        state.realtime.publish(
            "ORDER_UPDATED",
            Some(tenant_id),
            Some(member_id),
            json!({
                "order_id": order_id,
                "order_code": order_code,
                "status": "PENDING",
                "store_name": store.name,
                "pickup_code": pickup_code
            }),
        );

        Ok(OrderWithItemsDto {
            order: OrderRow::from_model(created_order, store.name),
            items: inserted_items,
        })
    })
    .await
}
