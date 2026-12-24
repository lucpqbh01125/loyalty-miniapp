use axum::extract::{Path, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::inventory_service;
use crate::services::inventory_service::dtos::supplier_dto::CreateSupplierRequest;
use crate::state::AppState;

pub async fn get_pos_suppliers(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("supplier_controller::get_pos_suppliers", async move {
        auth.require_pos_or_admin()?;
        let rows = inventory_service::list_suppliers(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn create_pos_supplier(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateSupplierRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("supplier_controller::create_pos_supplier", async move {
        auth.require_pos_or_admin()?;
        let created =
            inventory_service::create_pos_supplier(&state, auth.tenant_id(), payload).await?;
        Ok(ApiResponse::created(t("ctrl.supplier.created"), created))
    })
    .await
}

pub async fn get_portal_suppliers(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("supplier_controller::get_portal_suppliers", async move {
        auth.require_admin()?;
        let rows = inventory_service::list_suppliers(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn create_portal_supplier(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateSupplierRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("supplier_controller::create_portal_supplier", async move {
        auth.require_admin()?;
        let created = inventory_service::create_portal_supplier(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        Ok(ApiResponse::created(t("ctrl.supplier.created"), created))
    })
    .await
}

pub async fn update_portal_supplier(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(supplier_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<CreateSupplierRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("supplier_controller::update_portal_supplier", async move {
        auth.require_admin()?;
        let updated = inventory_service::update_portal_supplier(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            supplier_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.supplier.updated"),
            updated,
        ))
    })
    .await
}
