use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use axum::Json;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::services::order_service::dtos::order_dto::{
    AppCatalogQuery, CancelOrderRequest, CreateOrderRequest, NearestStoresQuery,
    UpdateAppConfigRequest, UpdateOrderStatusRequest, UpdateStoreLocationRequest,
};
use crate::services::order_service::{
    order_config_service, order_create_service, order_status_service,
};
use crate::state::AppState;

pub async fn get_app_config(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::get_app_config", async move {
        let cfg = order_config_service::get_app_config(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(cfg))
    })
    .await
}

pub async fn get_portal_app_config(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::get_portal_app_config", async move {
        auth.require_admin()?;
        let cfg = order_config_service::get_app_config(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(cfg))
    })
    .await
}

pub async fn update_portal_app_config(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<UpdateAppConfigRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::update_portal_app_config", async move {
        auth.require_admin()?;
        let updated =
            order_config_service::update_portal_app_config(&state, auth.tenant_id(), payload)
                .await?;
        Ok(ApiResponse::success_with_message("App configuration updated", updated))
    })
    .await
}

pub async fn get_nearest_stores(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<NearestStoresQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::get_nearest_stores", async move {
        let stores =
            order_config_service::get_nearest_stores(&state, auth.tenant_id(), query).await?;
        Ok(ApiResponse::success(stores))
    })
    .await
}

pub async fn list_portal_store_locations(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::list_portal_store_locations", async move {
        auth.require_admin()?;
        let stores =
            order_config_service::list_portal_store_locations(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(stores))
    })
    .await
}

pub async fn update_portal_store_location(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(store_id): Path<Uuid>,
    Json(payload): Json<UpdateStoreLocationRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::update_portal_store_location", async move {
        auth.require_admin()?;
        let updated = order_config_service::update_portal_store_location(
            &state,
            auth.tenant_id(),
            store_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message("Store location updated", updated))
    })
    .await
}

pub async fn get_app_catalog(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<AppCatalogQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::get_app_catalog", async move {
        let data =
            order_config_service::get_app_catalog(&state, auth.tenant_id(), query).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn create_app_order(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::create_app_order", async move {
        let member_id = auth.require_member_id()?;
        let created =
            order_create_service::create_app_order(&state, auth.tenant_id(), member_id, payload)
                .await?;
        Ok(ApiResponse::created("Order placed successfully", created))
    })
    .await
}

pub async fn list_app_orders(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::list_app_orders", async move {
        let member_id = auth.require_member_id()?;
        let orders =
            order_status_service::list_app_orders(&state, auth.tenant_id(), member_id).await?;
        Ok(ApiResponse::success(orders))
    })
    .await
}

pub async fn cancel_app_order(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(order_id): Path<Uuid>,
    Json(payload): Json<CancelOrderRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::cancel_app_order", async move {
        let member_id = auth.require_member_id()?;
        let updated = order_status_service::transition_order_status(
            &state,
            auth.tenant_id(),
            order_id,
            Some(member_id),
            "CANCELLED",
            payload.reason,
            "CUSTOMER",
            &member_id.to_string(),
        )
        .await?;
        Ok(ApiResponse::success_with_message("Order cancelled", updated))
    })
    .await
}

pub async fn list_staff_orders(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::list_staff_orders", async move {
        auth.require_pos_or_admin()?;
        let orders = order_status_service::list_staff_orders(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(orders))
    })
    .await
}

pub async fn update_staff_order_status(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(order_id): Path<Uuid>,
    Json(payload): Json<UpdateOrderStatusRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("order_controller::update_staff_order_status", async move {
        auth.require_pos_or_admin()?;
        let target_status = payload.status.trim().to_uppercase();
        let updated = order_status_service::transition_order_status(
            &state,
            auth.tenant_id(),
            order_id,
            None,
            &target_status,
            payload.cancel_reason,
            auth.role(),
            &auth.claims.sub,
        )
        .await?;
        Ok(ApiResponse::success_with_message("Order status updated", updated))
    })
    .await
}
