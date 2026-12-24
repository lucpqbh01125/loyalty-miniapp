use axum::extract::{Path, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t_args;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::pos_bill_service;
use crate::services::pos_bill_service::dtos::pos_bill_dto::{
    AppClaimBillRequest, CreateBillRequest, PosClaimBillRequest, PreviewBillPointsRequest,
    RefundBillRequest,
};
use crate::state::AppState;

pub async fn preview_bill_points(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<PreviewBillPointsRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("pos_bill_controller::preview_bill_points", async move {
        auth.require_pos_or_admin()?;
        let data =
            pos_bill_service::preview_bill_points(&state, auth.tenant_id(), payload).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn create_pos_bill(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateBillRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("pos_bill_controller::create_pos_bill", async move {
        auth.require_pos_or_admin()?;
        let (msg, data) = pos_bill_service::create_pos_bill(
            &state,
            auth.tenant_id(),
            auth.claims.store_id,
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        Ok(ApiResponse::created(msg, data))
    })
    .await
}

pub async fn get_pos_bills(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("pos_bill_controller::get_pos_bills", async move {
        auth.require_pos_or_admin()?;
        let rows = pos_bill_service::list_pos_bills(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn refund_pos_bill(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(bill_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<RefundBillRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("pos_bill_controller::refund_pos_bill", async move {
        auth.require_pos_or_admin()?;
        let (msg, data) = pos_bill_service::refund_pos_bill(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            bill_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}

pub async fn app_claim_bill_points(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<AppClaimBillRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("pos_bill_controller::app_claim_bill_points", async move {
        let member_id = auth.require_member_id()?;
        let data = pos_bill_service::claim_bill_for_member(
            &state,
            auth.tenant_id(),
            &payload.claim_code,
            member_id,
            auth.role(),
            &auth.claims.sub,
        )
        .await?;
        let pts = data
            .get("points_earned")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let bill_num = data
            .get("bill_number")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        Ok(ApiResponse::success_with_message(
            t_args("ctrl.bill.claimed_app", &[bill_num, &pts.to_string()]),
            data,
        ))
    })
    .await
}

pub async fn pos_claim_bill_for_member(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<PosClaimBillRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("pos_bill_controller::pos_claim_bill_for_member", async move {
        auth.require_pos_or_admin()?;
        let data = pos_bill_service::claim_bill_for_member(
            &state,
            auth.tenant_id(),
            &payload.claim_code,
            payload.member_id,
            auth.role(),
            &auth.claims.sub,
        )
        .await?;
        let pts = data
            .get("points_earned")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let bill_num = data
            .get("bill_number")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        Ok(ApiResponse::success_with_message(
            t_args("ctrl.bill.claimed_pos", &[&pts.to_string(), bill_num]),
            data,
        ))
    })
    .await
}
