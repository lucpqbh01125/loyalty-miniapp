use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::tenant::resolve_store_id;
use crate::common::try_catch::try_service;
use crate::repositories::sku_repository;
use crate::services::inventory_service::dtos::sku_dto::{CatalogQuery, CreateSkuRequest};
use crate::state::AppState;

pub async fn get_pos_catalog(
    state: &AppState,
    tenant_id: Uuid,
    claims_store_id: Option<Uuid>,
    query: CatalogQuery,
) -> Result<Value, AppError> {
    try_service("pos_catalog_service::get_pos_catalog", async {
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

        let items = sku_repository::list_pos_catalog(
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

pub async fn create_pos_sku(
    state: &AppState,
    tenant_id: Uuid,
    claims_store_id: Option<Uuid>,
    payload: CreateSkuRequest,
) -> Result<Value, AppError> {
    try_service("pos_catalog_service::create_pos_sku", async {
        let store_id =
            resolve_store_id(&state.db, tenant_id, payload.store_id, claims_store_id).await?;
        let init_qty = payload.initial_quantity.unwrap_or(0).max(0);
        let sku_code = payload.sku_code.trim().to_uppercase();
        let unit = payload.unit.unwrap_or_else(|| ts("svc.sku.default_unit"));

        let tx = state.db.begin().await?;
        let sku_id = sku_repository::insert_sku(
            &tx,
            tenant_id,
            &sku_code,
            &payload.barcode.unwrap_or_default(),
            payload.name.trim(),
            payload.category.trim(),
            payload.description.as_deref().unwrap_or("").trim(),
            payload.image_url.as_deref().unwrap_or("").trim(),
            payload.sale_price_vnd.max(0),
            payload.cost_price_vnd.unwrap_or(0).max(0),
            &unit,
            0,
            true,
        )
        .await?;

        sku_repository::seed_sku_inventories_across_stores(
            &tx, tenant_id, sku_id, store_id, init_qty, 10,
        )
        .await?;
        tx.commit().await?;

        Ok(json!({ "id": sku_id, "sku_code": sku_code }))
    })
    .await
}
