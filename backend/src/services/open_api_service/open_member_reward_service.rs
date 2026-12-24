use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::models::reward::RewardView;
use crate::repositories::open_api_repository;
use crate::services::open_api_service::dtos::open_api_dto::{
    OpenBalanceQuery, OpenConfirmRequest, OpenCreateMemberRequest, OpenReserveRequest,
};
use crate::services::reward_service::dtos::redemption_dto::{
    ConfirmedRedemptionOutput, ReservedRedemptionOutput,
};
use crate::services::reward_service::{confirm_redemption_tx, reserve_redemption_tx};
use crate::state::AppState;

pub(crate) async fn resolve_member(
    state: &AppState,
    tenant_id: Uuid,
    member_code: Option<&str>,
    phone: Option<&str>,
) -> Result<(Uuid, String, String, String, i64, i64), AppError> {
    let code = member_code.map(str::trim).filter(|s| !s.is_empty());
    let ph = phone.map(str::trim).filter(|s| !s.is_empty());
    if code.is_none() && ph.is_none() {
        return Err(AppError::Validation(ts("svc.open_api.member_key_required")));
    }
    open_api_repository::find_member_for_open_api(&state.db, tenant_id, code, ph)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.open_api.member_not_found")))
}

pub async fn open_create_member(
    state: &AppState,
    tenant_id: Uuid,
    tenant_code: &str,
    payload: OpenCreateMemberRequest,
) -> Result<(bool, Value), AppError> {
    try_service("open_member_reward_service::open_create_member", async {
        if let Some((id, code, tier, avail)) =
            open_api_repository::find_member_by_phone(&state.db, tenant_id, &payload.phone).await?
        {
            return Ok((
                true,
                json!({
                    "member_id": id,
                    "member_code": code,
                    "tier": tier,
                    "available_points": avail,
                    "existed": true
                }),
            ));
        }

        let prefix: String = tenant_code.chars().take(2).collect();
        let suffix = &Uuid::new_v4().to_string().replace('-', "")[..4].to_uppercase();
        let member_code = format!("MBR-{prefix}-API{suffix}");

        let created_id = open_api_repository::insert_open_api_member(
            &state.db,
            tenant_id,
            &member_code,
            &payload.full_name,
            &payload.phone,
            payload
                .zalo_user_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty()),
        )
        .await?;

        Ok((
            false,
            json!({
                "member_id": created_id,
                "member_code": member_code,
                "tier": "STANDARD",
                "available_points": 0,
                "existed": false
            }),
        ))
    })
    .await
}

pub async fn open_get_balance(
    state: &AppState,
    tenant_id: Uuid,
    query: OpenBalanceQuery,
) -> Result<Value, AppError> {
    try_service("open_member_reward_service::open_get_balance", async {
        let (id, code, full_name, tier, available_points, locked_points) = resolve_member(
            state,
            tenant_id,
            query.member_code.as_deref(),
            query.phone.as_deref(),
        )
        .await?;

        Ok(json!({
            "member_id": id,
            "member_code": code,
            "full_name": full_name,
            "tier": tier,
            "available_points": available_points,
            "locked_points": locked_points
        }))
    })
    .await
}

pub async fn open_get_rewards(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<RewardView>, AppError> {
    try_service("open_member_reward_service::open_get_rewards", async {
        open_api_repository::list_open_api_rewards(&state.db, tenant_id).await
    })
    .await
}

pub async fn open_reserve_redemption(
    state: &AppState,
    tenant_id: Uuid,
    tenant_code: &str,
    payload: OpenReserveRequest,
) -> Result<ReservedRedemptionOutput, AppError> {
    try_service("open_member_reward_service::open_reserve_redemption", async {
        let (member_id, _, _, _, _, _) = resolve_member(
            state,
            tenant_id,
            payload.member_code.as_deref(),
            payload.phone.as_deref(),
        )
        .await?;

        let tx = state.db.begin().await?;
        let reserved = reserve_redemption_tx(
            &tx,
            tenant_id,
            member_id,
            payload.reward_id,
            "OPEN_API",
            tenant_code,
        )
        .await?;
        tx.commit().await?;
        Ok(reserved)
    })
    .await
}

pub async fn open_confirm_redemption(
    state: &AppState,
    tenant_id: Uuid,
    tenant_code: &str,
    payload: OpenConfirmRequest,
) -> Result<ConfirmedRedemptionOutput, AppError> {
    try_service("open_member_reward_service::open_confirm_redemption", async {
        let tx = state.db.begin().await?;
        let confirmed = confirm_redemption_tx(
            &tx,
            tenant_id,
            &payload.one_time_code,
            None,
            None,
            "OPEN_API",
            tenant_code,
        )
        .await?;
        tx.commit().await?;
        Ok(confirmed)
    })
    .await
}
