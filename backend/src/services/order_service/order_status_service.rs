use std::collections::HashMap;

use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::try_catch::try_service;
use crate::models::entities::order;
use crate::repositories::order_repository::order_crud_repo;
use crate::services::order_service::dtos::order_dto::{
    OrderItemDto, OrderRow, OrderWithItemsDto,
};
use crate::services::order_service::order_loyalty_helper::{
    award_order_points, refund_order_points_and_stock,
};
use crate::state::AppState;

async fn enrich_orders(
    state: &AppState,
    tenant_id: Uuid,
    orders: Vec<order::Model>,
) -> Result<Vec<OrderWithItemsDto>, AppError> {
    if orders.is_empty() {
        return Ok(Vec::new());
    }
    let store_names = order_crud_repo::load_store_names(&state.db, tenant_id).await?;
    let order_ids: Vec<Uuid> = orders.iter().map(|o| o.id).collect();
    let items = order_crud_repo::list_items_for_orders(&state.db, &order_ids).await?;
    let mut items_by_order: HashMap<Uuid, Vec<OrderItemDto>> = HashMap::new();
    for item in items {
        items_by_order
            .entry(item.order_id)
            .or_default()
            .push(OrderItemDto::from(item));
    }
    Ok(orders
        .into_iter()
        .map(|o| {
            let oid = o.id;
            let sname = store_names.get(&o.store_id).cloned().unwrap_or_default();
            OrderWithItemsDto {
                order: OrderRow::from_model(o, sname),
                items: items_by_order.remove(&oid).unwrap_or_default(),
            }
        })
        .collect())
}

fn is_valid_transition(from: &str, to: &str, fulfillment_type: &str) -> bool {
    if to == "CANCELLED" {
        return !matches!(from, "COMPLETED" | "CANCELLED");
    }
    match (from, to) {
        ("PENDING", "CONFIRMED") => true,
        ("CONFIRMED", "PREPARING") => true,
        ("PREPARING", "READY") => true,
        ("READY", "DELIVERING") => fulfillment_type == "DELIVERY",
        ("READY", "COMPLETED") => true,
        ("DELIVERING", "COMPLETED") => true,
        _ => false,
    }
}

pub async fn list_app_orders(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<OrderWithItemsDto>, AppError> {
    try_service("order_status_service::list_app_orders", async move {
        let orders = order_crud_repo::list_member_orders(&state.db, tenant_id, member_id).await?;
        enrich_orders(state, tenant_id, orders).await
    })
    .await
}

pub async fn list_staff_orders(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<OrderWithItemsDto>, AppError> {
    try_service("order_status_service::list_staff_orders", async move {
        let orders = order_crud_repo::list_tenant_orders(&state.db, tenant_id).await?;
        enrich_orders(state, tenant_id, orders).await
    })
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn transition_order_status(
    state: &AppState,
    tenant_id: Uuid,
    order_id: Uuid,
    restrict_member_id: Option<Uuid>,
    target_status: &str,
    cancel_reason: Option<String>,
    actor_role: &str,
    actor_id: &str,
) -> Result<OrderWithItemsDto, AppError> {
    try_service("order_status_service::transition_order_status", async move {
        let valid_statuses = [
            "PENDING", "CONFIRMED", "PREPARING", "READY", "DELIVERING", "COMPLETED", "CANCELLED",
        ];
        if !valid_statuses.contains(&target_status) {
            return Err(AppError::BadRequest("Invalid order status".into()));
        }

        let tx = state
            .db
            .begin()
            .await
            .map_err(|e| AppError::Internal(format!("Failed to start transaction: {e}")))?;

        let current = order_crud_repo::lock_order(&tx, tenant_id, order_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Order not found".into()))?;

        if let Some(req_member) = restrict_member_id {
            if req_member != current.member_id {
                return Err(AppError::Forbidden("Cannot modify another member's order".into()));
            }
            if current.status != "PENDING" {
                return Err(AppError::BadRequest(
                    "Only PENDING orders can be cancelled by customer".into(),
                ));
            }
        }
        if current.status == "COMPLETED" || current.status == "CANCELLED" {
            return Err(AppError::Conflict(format!("Order is already {}", current.status)));
        }
        if !is_valid_transition(&current.status, target_status, &current.fulfillment_type) {
            return Err(AppError::BadRequest(format!(
                "Invalid status transition from {} to {}",
                current.status, target_status
            )));
        }

        let mut points_earned: i64 = 0;
        let member_id = current.member_id;
        let order_code = current.order_code.clone();

        if target_status == "CANCELLED" {
            refund_order_points_and_stock(&tx, tenant_id, &current, actor_role, actor_id).await?;
        } else if target_status == "COMPLETED" {
            points_earned =
                award_order_points(&tx, tenant_id, &current, actor_role, actor_id).await?;
        }

        let updated = order_crud_repo::update_order_status(
            &tx,
            current,
            target_status,
            points_earned,
            cancel_reason,
        )
        .await?;
        tx.commit()
            .await
            .map_err(|e| AppError::Internal(format!("Failed to commit status update: {e}")))?;

        state.realtime.publish(
            "ORDER_UPDATED",
            Some(tenant_id),
            Some(member_id),
            json!({
                "order_id": order_id,
                "order_code": order_code,
                "status": target_status,
                "points_earned": points_earned
            }),
        );

        let mut enriched = enrich_orders(state, tenant_id, vec![updated]).await?;
        enriched
            .pop()
            .ok_or_else(|| AppError::Internal("Missing updated order".into()))
    })
    .await
}
