use axum::extract::{Query, State};
use axum::response::IntoResponse;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::loyalty_service;
use crate::services::loyalty_service::dtos::ledger_dto::{
    AppLedgerQuery, ManualAdjustRequest, PortalLedgerQuery,
};
use crate::state::AppState;

pub async fn get_app_ledger(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<AppLedgerQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("ledger_controller::get_app_ledger", async move {
        let member_id = auth.require_member_id()?;
        let data =
            loyalty_service::get_app_ledger(&state, auth.tenant_id(), member_id, query).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn get_portal_ledger(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<PortalLedgerQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("ledger_controller::get_portal_ledger", async move {
        auth.require_admin()?;
        let (rows, norm, total) =
            loyalty_service::get_portal_ledger(&state, auth.tenant_id(), query).await?;
        Ok(ApiResponse::success_paginated_meta(rows, norm, total))
    })
    .await
}

pub async fn reconcile_portal_ledger(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("ledger_controller::reconcile_portal_ledger", async move {
        auth.require_admin()?;
        let data = loyalty_service::reconcile_portal_ledger(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn manual_adjust_points(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<ManualAdjustRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("ledger_controller::manual_adjust_points", async move {
        auth.require_admin()?;
        let data = loyalty_service::manual_adjust_points(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(t("ctrl.ledger.adjusted"), data))
    })
    .await
}
