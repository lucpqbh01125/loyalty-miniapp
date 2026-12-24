use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::models::inventory::SupplierView;
use crate::repositories::supplier_repository;
use crate::services::inventory_service::dtos::supplier_dto::CreateSupplierRequest;
use crate::state::AppState;

pub async fn list_suppliers(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<SupplierView>, AppError> {
    try_service("supplier_service::list_suppliers", async {
        supplier_repository::list_suppliers(&state.db, tenant_id).await
    })
    .await
}

pub async fn create_pos_supplier(
    state: &AppState,
    tenant_id: Uuid,
    payload: CreateSupplierRequest,
) -> Result<SupplierView, AppError> {
    try_service("supplier_service::create_pos_supplier", async {
        supplier_repository::insert_supplier(
            &state.db,
            tenant_id,
            &payload.code.trim().to_uppercase(),
            payload.name.trim(),
            &payload.phone.unwrap_or_default(),
            &payload.address.unwrap_or_default(),
        )
        .await
    })
    .await
}

pub async fn create_portal_supplier(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    payload: CreateSupplierRequest,
) -> Result<SupplierView, AppError> {
    try_service("supplier_service::create_portal_supplier", async {
        let code = payload.code.trim().to_uppercase();
        let name = payload.name.trim();
        if code.len() < 2 || name.len() < 2 {
            return Err(AppError::Validation(ts("svc.supplier.code_name_min")));
        }

        let tx = state.db.begin().await?;
        let created = supplier_repository::insert_supplier(
            &tx,
            tenant_id,
            &code,
            name,
            payload.phone.unwrap_or_default().trim(),
            payload.address.unwrap_or_default().trim(),
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "SUPPLIER_CREATED",
            "SUPPLIER",
            &created.code,
            &t_args("svc.supplier.audit_created", &[&created.name]),
            None,
            Some(json!({ "code": created.code, "name": created.name, "phone": created.phone })),
        )
        .await?;

        tx.commit().await?;
        Ok(created)
    })
    .await
}

pub async fn update_portal_supplier(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    supplier_id: Uuid,
    payload: CreateSupplierRequest,
) -> Result<SupplierView, AppError> {
    try_service("supplier_service::update_portal_supplier", async {
        let name = payload.name.trim();
        if name.len() < 2 {
            return Err(AppError::Validation(ts("svc.supplier.name_min")));
        }

        let tx = state.db.begin().await?;
        let updated = supplier_repository::update_supplier(
            &tx,
            supplier_id,
            tenant_id,
            name,
            payload.phone.unwrap_or_default().trim(),
            payload.address.unwrap_or_default().trim(),
        )
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.supplier.not_found")))?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "SUPPLIER_UPDATED",
            "SUPPLIER",
            &updated.code,
            &t_args("svc.supplier.audit_updated", &[&updated.name]),
            None,
            Some(json!({ "name": updated.name, "phone": updated.phone, "address": updated.address })),
        )
        .await?;

        tx.commit().await?;
        Ok(updated)
    })
    .await
}
