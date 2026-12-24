use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::member_service;
use crate::services::member_service::dtos::member_dto::{
    CreateMemberRequest, MergeMembersRequest, PortalMembersQuery, SegmentBonusRequest,
    UpdateMemberRequest,
};
use crate::state::AppState;

pub async fn portal_create_member(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateMemberRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("portal_member_controller::portal_create_member", async move {
        auth.require_admin()?;
        let data = member_service::create_member_shared(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            payload,
            true,
        )
        .await?;
        Ok(ApiResponse::created(t("ctrl.member.portal_created"), data))
    })
    .await
}

pub async fn update_portal_member(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(member_id): Path<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpdateMemberRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("portal_member_controller::update_portal_member", async move {
        auth.require_admin()?;
        let updated = member_service::update_portal_member(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            member_id,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.member.portal_updated"),
            updated,
        ))
    })
    .await
}

pub async fn grant_portal_segment_bonus(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<SegmentBonusRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller(
        "portal_member_controller::grant_portal_segment_bonus",
        async move {
            auth.require_admin()?;
            let (msg, data) = member_service::grant_portal_segment_bonus(
                &state,
                auth.tenant_id(),
                auth.role(),
                &auth.claims.sub,
                payload,
            )
            .await?;
            Ok(ApiResponse::success_with_message(msg, data))
        },
    )
    .await
}

pub async fn get_portal_members(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<PortalMembersQuery>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("portal_member_controller::get_portal_members", async move {
        auth.require_admin()?;
        let rows = member_service::list_portal_members(&state, auth.tenant_id(), query).await?;
        Ok(ApiResponse::success(rows))
    })
    .await
}

pub async fn get_portal_member_detail(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(member_id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    try_controller(
        "portal_member_controller::get_portal_member_detail",
        async move {
            auth.require_admin()?;
            let data =
                member_service::get_portal_member_detail(&state, auth.tenant_id(), member_id)
                    .await?;
            Ok(ApiResponse::success(data))
        },
    )
    .await
}

pub async fn merge_portal_members(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<MergeMembersRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("portal_member_controller::merge_portal_members", async move {
        auth.require_admin()?;
        let (msg, data) = member_service::merge_portal_members(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(msg, data))
    })
    .await
}
