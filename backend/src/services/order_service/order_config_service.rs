use chrono::Utc;
use sea_orm::{IntoActiveModel, Set};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::try_catch::try_service;
use crate::repositories::order_repository::order_config_repo;
use crate::services::order_service::dtos::order_dto::{
    AppCatalogQuery, AppCatalogSkuDto, NearestStoreDto, NearestStoresQuery, TenantAppConfigDto,
    UpdateAppConfigRequest, UpdateStoreLocationRequest,
};
use crate::state::AppState;

pub(crate) fn haversine_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371.0_f64;
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    (r * c * 100.0).round() / 100.0
}

pub async fn get_app_config(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<TenantAppConfigDto, AppError> {
    try_service("order_config_service::get_app_config", async move {
        let model = order_config_repo::ensure_app_config(&state.db, tenant_id).await?;
        Ok(TenantAppConfigDto::from(model))
    })
    .await
}

pub async fn update_portal_app_config(
    state: &AppState,
    tenant_id: Uuid,
    payload: UpdateAppConfigRequest,
) -> Result<TenantAppConfigDto, AppError> {
    try_service("order_config_service::update_portal_app_config", async move {
        let current = order_config_repo::ensure_app_config(&state.db, tenant_id).await?;
        let mut active = current.clone().into_active_model();
        active.enable_ordering = Set(payload.enable_ordering.unwrap_or(current.enable_ordering));
        active.enable_delivery = Set(payload.enable_delivery.unwrap_or(current.enable_delivery));
        active.enable_pickup = Set(payload.enable_pickup.unwrap_or(current.enable_pickup));
        active.enable_store_locator =
            Set(payload.enable_store_locator.unwrap_or(current.enable_store_locator));
        active.enable_loyalty_checkout = Set(payload
            .enable_loyalty_checkout
            .unwrap_or(current.enable_loyalty_checkout));
        active.delivery_fee_default =
            Set(payload.delivery_fee_default.unwrap_or(current.delivery_fee_default));
        active.free_delivery_threshold =
            Set(payload.free_delivery_threshold.or(current.free_delivery_threshold));
        active.max_delivery_radius_km = Set(payload
            .max_delivery_radius_km
            .unwrap_or(current.max_delivery_radius_km));
        active.min_order_amount =
            Set(payload.min_order_amount.unwrap_or(current.min_order_amount));
        active.payment_methods = Set(payload.payment_methods.unwrap_or(current.payment_methods));
        active.updated_at = Set(Utc::now());

        let updated = order_config_repo::update_app_config(&state.db, active).await?;
        Ok(TenantAppConfigDto::from(updated))
    })
    .await
}

pub async fn get_nearest_stores(
    state: &AppState,
    tenant_id: Uuid,
    query: NearestStoresQuery,
) -> Result<Vec<NearestStoreDto>, AppError> {
    try_service("order_config_service::get_nearest_stores", async move {
        let rows = order_config_repo::list_active_stores(&state.db, tenant_id).await?;
        let mut stores: Vec<NearestStoreDto> =
            rows.into_iter().map(NearestStoreDto::from).collect();

        if let (Some(lat), Some(lng)) = (query.lat, query.lng) {
            for store in &mut stores {
                if let (Some(slat), Some(slng)) = (store.latitude, store.longitude) {
                    store.distance_km = Some(haversine_km(lat, lng, slat, slng));
                }
            }
            stores.sort_by(|a, b| {
                a.distance_km
                    .unwrap_or(f64::MAX)
                    .partial_cmp(&b.distance_km.unwrap_or(f64::MAX))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        Ok(stores)
    })
    .await
}

pub async fn list_portal_store_locations(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<NearestStoreDto>, AppError> {
    try_service("order_config_service::list_portal_store_locations", async move {
        let rows = order_config_repo::list_all_stores(&state.db, tenant_id).await?;
        Ok(rows.into_iter().map(NearestStoreDto::from).collect())
    })
    .await
}

pub async fn update_portal_store_location(
    state: &AppState,
    tenant_id: Uuid,
    store_id: Uuid,
    payload: UpdateStoreLocationRequest,
) -> Result<NearestStoreDto, AppError> {
    try_service("order_config_service::update_portal_store_location", async move {
        let updated = order_config_repo::update_store_location(
            &state.db,
            tenant_id,
            store_id,
            payload.address.map(|s| s.trim().to_string()),
            payload.latitude,
            payload.longitude,
            payload.open_hours.map(|s| s.trim().to_string()),
            payload.phone.map(|s| s.trim().to_string()),
        )
        .await?;
        Ok(NearestStoreDto::from(updated))
    })
    .await
}

pub async fn get_app_catalog(
    state: &AppState,
    tenant_id: Uuid,
    query: AppCatalogQuery,
) -> Result<Value, AppError> {
    try_service("order_config_service::get_app_catalog", async move {
        let store_id = match query.store_id {
            Some(sid) => {
                let store = order_config_repo::find_active_store(&state.db, tenant_id, sid)
                    .await?
                    .ok_or_else(|| AppError::NotFound("Store not found".into()))?;
                store.id
            }
            None => order_config_repo::find_first_active_store(&state.db, tenant_id)
                .await?
                .map(|s| s.id)
                .ok_or_else(|| AppError::NotFound("No active store found".into()))?,
        };

        let category = query
            .category
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "ALL");
        let search = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty());

        let pairs = order_config_repo::list_active_skus_with_inventory(
            &state.db,
            tenant_id,
            store_id,
            category,
            search,
        )
        .await?;

        let items: Vec<AppCatalogSkuDto> = pairs
            .into_iter()
            .map(|(sku_model, qty)| AppCatalogSkuDto::from_sku(sku_model, qty))
            .collect();

        Ok(json!({
            "store_id": store_id,
            "items": items
        }))
    })
    .await
}
