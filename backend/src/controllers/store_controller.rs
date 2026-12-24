use axum::extract::{Path, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::tenant_service;
use crate::services::tenant_service::dtos::store_dto::{CreateStoreRequest, UpdateStoreRequest};
use crate::state::AppState;

pub async fn create_portal_store(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateStoreRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("store_controller::create_portal_store", async move {
        auth.require_admin()?;
        let store = tenant_service::create_portal_store(&state, auth.tenant_id(), payload).await?;
        Ok(ApiResponse::created(t("ctrl.store.created"), store))
    })
    .await
}

pub async fn get_portal_stores(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("store_controller::get_portal_stores", async move {
        auth.require_admin()?;
        let stores = tenant_service::list_portal_stores(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(stores))
    })
    .await
}

pub async fn update_portal_store(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(store_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpdateStoreRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("store_controller::update_portal_store", async move {
        auth.require_admin()?;
        let updated = tenant_service::update_portal_store(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            store_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.store.updated"),
            updated,
        ))
    })
    .await
}
