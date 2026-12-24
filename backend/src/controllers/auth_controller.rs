use axum::extract::{Query, State};
use axum::response::{Html, IntoResponse};

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::auth_service;
use crate::services::auth_service::dtos::auth_dto::{
    DemoSwitchRequest, ZaloDomainVerifierRequest, ZaloExchangeRequest, ZaloLoginUrlQuery,
    ZaloSandboxRequest,
};
use crate::state::AppState;

pub async fn demo_switch_context(
    State(state): State<AppState>,
    ValidatedJson(payload): ValidatedJson<DemoSwitchRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("auth_controller::demo_switch_context", async move {
        let data = auth_service::demo_switch_context(&state, payload).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn get_zalo_status(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("auth_controller::get_zalo_status", async move {
        let data = auth_service::get_zalo_status(&state).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn get_zalo_login_url(
    State(state): State<AppState>,
    Query(query): Query<ZaloLoginUrlQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("auth_controller::get_zalo_login_url", async move {
        let data = auth_service::get_zalo_login_url(&state, query).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn exchange_zalo_auth(
    State(state): State<AppState>,
    ValidatedJson(payload): ValidatedJson<ZaloExchangeRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("auth_controller::exchange_zalo_auth", async move {
        let data = auth_service::exchange_zalo_auth(&state, payload).await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.auth.zalo_login_ok"),
            data,
        ))
    })
    .await
}

pub async fn get_auth_me(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("auth_controller::get_auth_me", async move {
        let data = auth_service::get_auth_me(&state, &auth.claims).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn zalo_sandbox_login(
    State(state): State<AppState>,
    ValidatedJson(payload): ValidatedJson<ZaloSandboxRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("auth_controller::zalo_sandbox_login", async move {
        let data = auth_service::zalo_sandbox_login(&state, payload).await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.auth.zalo_sandbox_ok"),
            data,
        ))
    })
    .await
}

pub async fn set_zalo_domain_verifier(
    State(state): State<AppState>,
    ValidatedJson(payload): ValidatedJson<ZaloDomainVerifierRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("auth_controller::set_zalo_domain_verifier", async move {
        let data = auth_service::set_zalo_domain_verifier(&state, payload).await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.auth.zalo_verifier_saved"),
            data,
        ))
    })
    .await
}

pub async fn serve_zalo_domain_verifier(
    State(state): State<AppState>,
) -> Result<Html<String>, AppError> {
    try_controller("auth_controller::serve_zalo_domain_verifier", async move {
        let html = auth_service::get_zalo_domain_verifier_html(&state).await?;
        Ok(Html(html))
    })
    .await
}
