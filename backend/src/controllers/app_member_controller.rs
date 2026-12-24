use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::member_service;
use crate::services::member_service::dtos::member_dto::{
    ConsentRequest, CreateMemberRequest, PosAssistReserveRequest, PosMemberLookupQuery,
};
use crate::state::AppState;

pub async fn submit_app_consent(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<ConsentRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("app_member_controller::submit_app_consent", async move {
        auth.require_customer()?;
        let (msg, data) = member_service::submit_app_consent(
            &state,
            auth.tenant_id(),
            auth.claims.member_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}

pub async fn get_app_home(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("app_member_controller::get_app_home", async move {
        auth.require_customer()?;
        let data = member_service::get_app_home(
            &state,
            auth.tenant_id(),
            auth.claims.is_guest,
            auth.claims.member_id,
        )
        .await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn get_app_qr(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("app_member_controller::get_app_qr", async move {
        let member_id = auth.require_member_id()?;
        let data = member_service::get_app_qr(&state, auth.tenant_id(), member_id).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn pos_lookup_member(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<PosMemberLookupQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("app_member_controller::pos_lookup_member", async move {
        auth.require_pos_or_admin()?;
        let data = member_service::pos_lookup_member(&state, auth.tenant_id(), query).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn pos_create_member(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateMemberRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("app_member_controller::pos_create_member", async move {
        auth.require_pos_or_admin()?;
        let data = member_service::create_member_shared(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            payload,
            false,
        )
        .await?;
        let pts = data
            .get("welcome_points_awarded")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let msg = if pts > 0 {
            t_args("ctrl.member.pos_created_with_bonus", &[&pts.to_string()])
        } else {
            ts("ctrl.member.pos_created")
        };
        Ok(ApiResponse::created(msg, data))
    })
    .await
}

pub async fn pos_assist_reserve_reward(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(member_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<PosAssistReserveRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller(
        "app_member_controller::pos_assist_reserve_reward",
        async move {
            auth.require_pos_or_admin()?;
            let reserved = member_service::pos_assist_reserve_reward(
                &state,
                auth.tenant_id(),
                auth.role(),
                &auth.claims.sub,
                member_id,
                payload,
            )
            .await?;
            let msg = t_args(
                "ctrl.member.pos_assist_reserved",
                &[&reserved.reward_name, &reserved.one_time_code],
            );
            Ok(ApiResponse::created(msg, reserved))
        },
    )
    .await
}
