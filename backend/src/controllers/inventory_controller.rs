use axum::extract::State;
use axum::response::IntoResponse;

use crate::common::error::AppError;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::inventory_service;
use crate::services::inventory_service::dtos::inventory_dto::{
    AdjustInventoryRequest, CreateStockInRequest,
};
use crate::state::AppState;

pub async fn get_stock_in_receipts(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("inventory_controller::get_stock_in_receipts", async move {
        auth.require_pos_or_admin()?;
        let rows = inventory_service::list_stock_in_receipts(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn create_stock_in_receipt(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateStockInRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("inventory_controller::create_stock_in_receipt", async move {
        auth.require_pos_or_admin()?;
        let (msg, data) = inventory_service::create_stock_in_receipt(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            &auth.claims.sub,
            payload,
        )
        .await?;
        Ok(ApiResponse::created(msg, data))
    })
    .await
}

pub async fn adjust_portal_inventory(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<AdjustInventoryRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("inventory_controller::adjust_portal_inventory", async move {
        auth.require_admin()?;
        let (msg, data) = inventory_service::adjust_portal_inventory(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}
