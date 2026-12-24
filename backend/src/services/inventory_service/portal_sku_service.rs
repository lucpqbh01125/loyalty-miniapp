use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::tenant::resolve_store_id;
use crate::common::try_catch::try_service;
use crate::constants::events::INVENTORY_UPDATED;
use crate::repositories::{inventory_repository, sku_repository};
use crate::services::inventory_service::dtos::sku_dto::{CatalogQuery, UpsertPortalSkuRequest};
use crate::state::AppState;

pub async fn get_portal_skus(
    state: &AppState,
    tenant_id: Uuid,
    claims_store_id: Option<Uuid>,
    query: CatalogQuery,
) -> Result<Value, AppError> {
    try_service("portal_sku_service::get_portal_skus", async {
        let store_id =
            resolve_store_id(&state.db, tenant_id, query.store_id, claims_store_id).await?;
        let search = query
            .q
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{}%", s.to_lowercase()));
        let cat = query
            .category
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "ALL");

        let items = sku_repository::list_portal_skus(
            &state.db,
            tenant_id,
            store_id,
            cat,
            search.as_deref(),
        )
        .await?;

        Ok(json!({ "store_id": store_id, "items": items }))
    })
    .await
}

pub async fn create_portal_sku(
    state: &AppState,
    tenant_id: Uuid,
    claims_store_id: Option<Uuid>,
    actor_role: &str,
    actor_id: &str,
    payload: UpsertPortalSkuRequest,
) -> Result<Value, AppError> {
    try_service("portal_sku_service::create_portal_sku", async {
        let sku_code = payload
            .sku_code
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_uppercase();
        if sku_code.len() < 2 {
            return Err(AppError::Validation(ts("svc.sku.code_name_cat_required")));
        }

        let store_id =
            resolve_store_id(&state.db, tenant_id, payload.store_id, claims_store_id).await?;
        let init_qty = payload.initial_quantity.unwrap_or(0).max(0);
        let threshold = payload.low_stock_threshold.unwrap_or(10).max(0);
        let is_active = payload.is_active.unwrap_or(true);
        let sale_price = payload.sale_price_vnd.max(0);
        let cost_price = payload.cost_price_vnd.unwrap_or(0).max(0);
        let unit = payload
            .unit
            .unwrap_or_else(|| ts("svc.sku.default_unit"));

        let tx = state.db.begin().await?;
        let sku_id = sku_repository::insert_sku(
            &tx,
            tenant_id,
            &sku_code,
            payload.barcode.unwrap_or_default().trim(),
            &payload.name,
            &payload.category,
            payload.description.as_deref().unwrap_or("").trim(),
            payload.image_url.as_deref().unwrap_or("").trim(),
            sale_price,
            cost_price,
            unit.trim(),
            payload.bonus_points.unwrap_or(0).max(0),
            is_active,
        )
        .await?;

        sku_repository::seed_sku_inventories_across_stores(
            &tx, tenant_id, sku_id, store_id, init_qty, threshold,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "SKU_CREATED",
            "SKU",
            &sku_code,
            &t_args("svc.sku.audit_created", &[&payload.name]),
            None,
            Some(json!({ "sku_code": sku_code, "sale_price_vnd": sale_price, "cost_price_vnd": cost_price })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            INVENTORY_UPDATED,
            Some(tenant_id),
            None,
            json!({ "store_id": store_id, "sku_id": sku_id }),
        );

        Ok(json!({ "id": sku_id, "sku_code": sku_code }))
    })
    .await
}

pub async fn update_portal_sku(
    state: &AppState,
    tenant_id: Uuid,
    claims_store_id: Option<Uuid>,
    actor_role: &str,
    actor_id: &str,
    sku_id: Uuid,
    payload: UpsertPortalSkuRequest,
) -> Result<Value, AppError> {
    try_service("portal_sku_service::update_portal_sku", async {
        let tx = state.db.begin().await?;
        let (old_code, old_sale, old_cost, old_active) =
            sku_repository::lock_sku_for_update(&tx, sku_id, tenant_id)
                .await?
                .ok_or_else(|| AppError::NotFound(ts("repo_sku_not_found")))?;

        let next_active = payload.is_active.unwrap_or(old_active);
        let next_sale = payload.sale_price_vnd.max(0);
        let next_cost = payload.cost_price_vnd.unwrap_or(old_cost).max(0);
        let unit = payload
            .unit
            .unwrap_or_else(|| ts("svc.sku.default_unit"));

        sku_repository::update_sku(
            &tx,
            sku_id,
            tenant_id,
            payload.barcode.unwrap_or_default().trim(),
            &payload.name,
            &payload.category,
            payload.description.as_deref().unwrap_or("").trim(),
            payload.image_url.as_deref().unwrap_or("").trim(),
            next_sale,
            next_cost,
            unit.trim(),
            payload.bonus_points.map(|v| v.max(0)),
            next_active,
        )
        .await?;

        if let Some(threshold) = payload.low_stock_threshold {
            let store_id =
                resolve_store_id(&state.db, tenant_id, payload.store_id, claims_store_id).await?;
            inventory_repository::upsert_inventory_threshold(
                &tx,
                tenant_id,
                store_id,
                sku_id,
                threshold.max(0),
            )
            .await?;
        }

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "SKU_UPDATED",
            "SKU",
            &old_code,
            &t_args("svc.sku.audit_updated", &[&payload.name]),
            Some(json!({ "sale_price_vnd": old_sale, "cost_price_vnd": old_cost, "is_active": old_active })),
            Some(json!({ "sale_price_vnd": next_sale, "cost_price_vnd": next_cost, "is_active": next_active })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            INVENTORY_UPDATED,
            Some(tenant_id),
            None,
            json!({ "sku_id": sku_id }),
        );

        Ok(json!({ "id": sku_id, "sku_code": old_code }))
    })
    .await
}
