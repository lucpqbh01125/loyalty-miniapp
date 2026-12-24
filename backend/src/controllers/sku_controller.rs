use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::inventory_service;
use crate::services::inventory_service::dtos::sku_dto::{
    CatalogQuery, CreateSkuRequest, UpsertPortalSkuRequest,
};
use crate::state::AppState;

pub async fn get_pos_catalog(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<CatalogQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("sku_controller::get_pos_catalog", async move {
        auth.require_pos_or_admin()?;
        let data = inventory_service::get_pos_catalog(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            query,
        )
        .await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn create_pos_sku(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateSkuRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("sku_controller::create_pos_sku", async move {
        auth.require_pos_or_admin()?;
        let data = inventory_service::create_pos_sku(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::created(t("ctrl.sku.created"), data))
    })
    .await
}

pub async fn get_portal_skus(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<CatalogQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("sku_controller::get_portal_skus", async move {
        auth.require_admin()?;
        let data = inventory_service::get_portal_skus(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            query,
        )
        .await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn create_portal_sku(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<UpsertPortalSkuRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("sku_controller::create_portal_sku", async move {
        auth.require_admin()?;
        let data = inventory_service::create_portal_sku(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        Ok(ApiResponse::created(t("ctrl.sku.created"), data))
    })
    .await
}

pub async fn update_portal_sku(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(sku_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpsertPortalSkuRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("sku_controller::update_portal_sku", async move {
        auth.require_admin()?;
        let data = inventory_service::update_portal_sku(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            auth.role(),
            &auth.claims.sub,
            sku_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(t("ctrl.sku.updated"), data))
    })
    .await
}

pub async fn toggle_portal_sku(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(sku_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("sku_controller::toggle_portal_sku", async move {
        auth.require_admin()?;
        let (is_active, data) = inventory_service::toggle_portal_sku(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            sku_id,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            if is_active {
                t("ctrl.sku.enabled")
            } else {
                t("ctrl.sku.disabled")
            },
            data,
        ))
    })
    .await
}
