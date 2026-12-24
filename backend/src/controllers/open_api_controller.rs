use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::common::error::AppError;
use crate::common::i18n::{t, t_args};
use crate::common::middleware::{require_idempotency_key, OpenApiTenant};
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::open_api_service::dtos::open_api_dto::{
    OpenBalanceQuery, OpenConfirmRequest, OpenCreateMemberRequest, OpenRefundRequest,
    OpenReserveRequest, OpenTransactionRequest,
};
use crate::services::open_api_service::{self, OpenTransactionOutcome};
use crate::state::AppState;

pub async fn open_create_member(
    State(state): State<AppState>,
    api_tenant: OpenApiTenant,
    ValidatedJson(payload): ValidatedJson<OpenCreateMemberRequest>,
) -> Result<Response, AppError> {
    try_controller("open_api_controller::open_create_member", async move {
        let (existed, data) = open_api_service::open_create_member(
            &state,
            api_tenant.tenant_id,
            &api_tenant.tenant_code,
            payload,
        )
        .await?;
        if existed {
            Ok(ApiResponse::success_with_message(t("ctrl.open_api.member_exists"), data).into_response())
        } else {
            Ok(ApiResponse::created(t("ctrl.open_api.member_created"), data))
        }
    })
    .await
}

pub async fn open_get_balance(
    State(state): State<AppState>,
    api_tenant: OpenApiTenant,
    Query(query): Query<OpenBalanceQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("open_api_controller::open_get_balance", async move {
        let data =
            open_api_service::open_get_balance(&state, api_tenant.tenant_id, query).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn open_create_transaction(
    State(state): State<AppState>,
    api_tenant: OpenApiTenant,
    headers: HeaderMap,
    ValidatedJson(payload): ValidatedJson<OpenTransactionRequest>,
) -> Result<Response, AppError> {
    try_controller("open_api_controller::open_create_transaction", async move {
        let idem_key = require_idempotency_key(&headers, api_tenant.locale)?;
        match open_api_service::open_create_transaction(
            &state,
            api_tenant.tenant_id,
            &api_tenant.tenant_code,
            idem_key,
            payload,
        )
        .await?
        {
            OpenTransactionOutcome::Replayed { status_code, body } => {
                let status = StatusCode::from_u16(status_code).unwrap_or(StatusCode::OK);
                Ok((
                    status,
                    Json(json!({
                        "success": true,
                        "message": t("ctrl.open_api.tx_replayed"),
                        "data": body
                    })),
                )
                    .into_response())
            }
            OpenTransactionOutcome::Created {
                points_earned,
                body,
            } => Ok(ApiResponse::success_with_message(
                t_args("ctrl.open_api.tx_earned", &[&points_earned.to_string()]),
                body,
            )
            .into_response()),
        }
    })
    .await
}

pub async fn open_refund_transaction(
    State(state): State<AppState>,
    api_tenant: OpenApiTenant,
    headers: HeaderMap,
    ValidatedJson(payload): ValidatedJson<OpenRefundRequest>,
) -> Result<Response, AppError> {
    try_controller("open_api_controller::open_refund_transaction", async move {
        let idem_key = require_idempotency_key(&headers, api_tenant.locale)?;
        let (replayed, data) = open_api_service::open_refund_transaction(
            &state,
            api_tenant.tenant_id,
            &api_tenant.tenant_code,
            idem_key,
            payload,
        )
        .await?;

        let msg = if replayed {
            t("ctrl.open_api.refund_replayed")
        } else {
            t("ctrl.open_api.refund_ok")
        };
        Ok(ApiResponse::success_with_message(msg, data).into_response())
    })
    .await
}

pub async fn open_get_rewards(
    State(state): State<AppState>,
    api_tenant: OpenApiTenant,
) -> Result<impl IntoResponse, AppError> {
    try_controller("open_api_controller::open_get_rewards", async move {
        let rows = open_api_service::open_get_rewards(&state, api_tenant.tenant_id).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn open_reserve_redemption(
    State(state): State<AppState>,
    api_tenant: OpenApiTenant,
    ValidatedJson(payload): ValidatedJson<OpenReserveRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("open_api_controller::open_reserve_redemption", async move {
        let reserved = open_api_service::open_reserve_redemption(
            &state,
            api_tenant.tenant_id,
            &api_tenant.tenant_code,
            payload,
        )
        .await?;
        Ok(ApiResponse::created(t("ctrl.open_api.reserve_ok"), reserved))
    })
    .await
}

pub async fn open_confirm_redemption(
    State(state): State<AppState>,
    api_tenant: OpenApiTenant,
    ValidatedJson(payload): ValidatedJson<OpenConfirmRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("open_api_controller::open_confirm_redemption", async move {
        let confirmed = open_api_service::open_confirm_redemption(
            &state,
            api_tenant.tenant_id,
            &api_tenant.tenant_code,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.open_api.confirm_ok"),
            confirmed,
        ))
    })
    .await
}
