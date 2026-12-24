use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::plans::{PLAN_BASIC, PLAN_BUSINESS};
use crate::models::store::StoreRow;
use crate::repositories::{store_repository, tenant_repository};
use crate::services::tenant_service::dtos::store_dto::{CreateStoreRequest, UpdateStoreRequest};
use crate::state::AppState;

pub async fn create_portal_store(
    state: &AppState,
    tenant_id: Uuid,
    payload: CreateStoreRequest,
) -> Result<StoreRow, AppError> {
    try_service("store_service::create_portal_store", async {
        let tx = state.db.begin().await?;
        let (plan, max_stores_override) =
            tenant_repository::fetch_tenant_plan_and_quota(&tx, tenant_id).await?;
        let store_count = store_repository::count_active_stores(&tx, tenant_id).await?;

        let max_stores = max_stores_override.map(i64::from).unwrap_or(match plan.as_str() {
            PLAN_BASIC => 2,
            PLAN_BUSINESS => 15,
            _ => i64::MAX,
        });

        if store_count >= max_stores {
            return Err(AppError::Forbidden(t_args(
                "svc.store.plan_limit_reached",
                &[&plan, &max_stores.to_string()],
            )));
        }

        let store = store_repository::insert_store(
            &tx,
            tenant_id,
            &payload.code.trim().to_uppercase(),
            payload.name.trim(),
            payload.address.unwrap_or_default().trim(),
        )
        .await?;

        store_repository::seed_store_inventories_for_skus(&tx, tenant_id, store.id).await?;
        tx.commit().await?;
        Ok(store)
    })
    .await
}

pub async fn list_portal_stores(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<StoreRow>, AppError> {
    try_service("store_service::list_portal_stores", async {
        store_repository::list_tenant_stores(&state.db, tenant_id).await
    })
    .await
}

pub async fn update_portal_store(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    store_id: Uuid,
    payload: UpdateStoreRequest,
) -> Result<StoreRow, AppError> {
    try_service("store_service::update_portal_store", async {
        let tx = state.db.begin().await?;
        let current = store_repository::lock_store_by_id(&tx, store_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_store_not_found")))?;

        let next_active = payload.is_active.unwrap_or(current.is_active);
        if current.is_active && !next_active {
            let active_count = store_repository::count_active_stores(&tx, tenant_id).await?;
            if active_count <= 1 {
                return Err(AppError::Conflict(ts("svc.store.min_one_active")));
            }
        }

        let next_code = payload
            .code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_uppercase)
            .unwrap_or_else(|| current.code.clone());
        let next_address = payload
            .address
            .as_deref()
            .map(str::trim)
            .unwrap_or(&current.address);

        let updated = store_repository::update_store(
            &tx,
            tenant_id,
            store_id,
            &next_code,
            &payload.name,
            next_address,
            next_active,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "STORE_UPDATED",
            "STORE",
            &updated.code,
            &t_args("svc.store.audit_updated", &[&updated.name]),
            Some(json!({ "name": current.name, "address": current.address, "is_active": current.is_active })),
            Some(json!({ "name": updated.name, "address": updated.address, "is_active": updated.is_active })),
        )
        .await?;

        tx.commit().await?;
        Ok(updated)
    })
    .await
}
