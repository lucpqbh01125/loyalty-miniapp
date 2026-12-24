use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::tenant::resolve_store_id;
use crate::common::try_catch::try_service;
use crate::constants::events::INVENTORY_UPDATED;
use crate::models::inventory::StockInReceiptView;
use crate::repositories::{inventory_repository, sku_repository};
use crate::services::inventory_service::dtos::inventory_dto::{
    AdjustInventoryRequest, CreateStockInRequest,
};
use crate::state::AppState;

pub async fn list_stock_in_receipts(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<StockInReceiptView>, AppError> {
    try_service("stock_service::list_stock_in_receipts", async {
        inventory_repository::list_stock_in_receipts(&state.db, tenant_id).await
    })
    .await
}

pub async fn create_stock_in_receipt(
    state: &AppState,
    tenant_id: Uuid,
    claims_store_id: Option<Uuid>,
    actor_id: &str,
    payload: CreateStockInRequest,
) -> Result<(String, Value), AppError> {
    try_service("stock_service::create_stock_in_receipt", async {
        let store_id =
            resolve_store_id(&state.db, tenant_id, payload.store_id, claims_store_id).await?;
        let total_cost = i64::from(payload.quantity) * payload.unit_cost_vnd;

        let tx = state.db.begin().await?;
        let receipt_id = inventory_repository::insert_stock_in_receipt(
            &tx,
            tenant_id,
            store_id,
            payload.supplier_id,
            payload.sku_id,
            payload.quantity,
            payload.unit_cost_vnd,
            total_cost,
            &payload.note.unwrap_or_default(),
            actor_id,
        )
        .await?;

        let new_qty = inventory_repository::upsert_stock_in_inventory(
            &tx,
            tenant_id,
            store_id,
            payload.sku_id,
            payload.quantity,
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            INVENTORY_UPDATED,
            Some(tenant_id),
            None,
            json!({ "store_id": store_id, "sku_id": payload.sku_id, "new_quantity": new_qty }),
        );

        let msg = t_args(
            "svc.stock.in_success",
            &[&payload.quantity.to_string(), &new_qty.to_string()],
        );
        Ok((
            msg,
            json!({
                "receipt_id": receipt_id,
                "total_cost_vnd": total_cost,
                "new_stock_quantity": new_qty
            }),
        ))
    })
    .await
}

pub async fn adjust_portal_inventory(
    state: &AppState,
    tenant_id: Uuid,
    claims_store_id: Option<Uuid>,
    actor_role: &str,
    actor_id: &str,
    payload: AdjustInventoryRequest,
) -> Result<(String, Value), AppError> {
    try_service("stock_service::adjust_portal_inventory", async {
        let store_id =
            resolve_store_id(&state.db, tenant_id, payload.store_id, claims_store_id).await?;

        let tx = state.db.begin().await?;
        let (sku_code, sku_name) = sku_repository::find_sku_meta(&tx, payload.sku_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_sku_not_found")))?;

        let (old_qty, old_threshold) = inventory_repository::lock_inventory_qty_and_threshold(
            &tx,
            store_id,
            payload.sku_id,
            tenant_id,
        )
        .await?
        .unwrap_or((0, 10));
        let next_threshold = payload.low_stock_threshold.unwrap_or(old_threshold).max(0);

        inventory_repository::upsert_inventory_adjustment(
            &tx,
            tenant_id,
            store_id,
            payload.sku_id,
            payload.new_quantity,
            next_threshold,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "INVENTORY_ADJUSTED",
            "INVENTORY",
            &sku_code,
            &payload.reason,
            Some(json!({ "store_id": store_id, "quantity": old_qty, "low_stock_threshold": old_threshold })),
            Some(json!({
                "store_id": store_id,
                "quantity": payload.new_quantity,
                "low_stock_threshold": next_threshold,
                "delta": payload.new_quantity - old_qty
            })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            INVENTORY_UPDATED,
            Some(tenant_id),
            None,
            json!({ "store_id": store_id, "sku_id": payload.sku_id, "new_quantity": payload.new_quantity }),
        );

        let msg = t_args(
            "svc.stock.adjust_success",
            &[
                &sku_name,
                &old_qty.to_string(),
                &payload.new_quantity.to_string(),
            ],
        );
        Ok((
            msg,
            json!({
                "sku_id": payload.sku_id,
                "sku_code": sku_code,
                "old_quantity": old_qty,
                "new_quantity": payload.new_quantity,
                "low_stock_threshold": next_threshold
            }),
        ))
    })
    .await
}
