use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::domain::tier::meets_min_tier;
use crate::models::reward::RewardView;
use crate::repositories::reward_repository;
use crate::services::reward_service::dtos::reward_dto::{AppRewardsQuery, UpsertRewardRequest};
use crate::state::AppState;

pub async fn get_app_rewards(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Option<Uuid>,
    query: AppRewardsQuery,
) -> Result<Value, AppError> {
    try_service("reward_catalog_service::get_app_rewards", async {
        let (member_points, member_tier) = if let Some(mid) = member_id {
            reward_repository::fetch_member_points_and_tier(&state.db, mid, tenant_id)
                .await?
                .unwrap_or((0, "STANDARD".to_string()))
        } else {
            (0, "STANDARD".to_string())
        };

        let mut rewards = reward_repository::list_active_rewards(&state.db, tenant_id).await?;
        match query.filter.as_deref().unwrap_or("all") {
            "affordable" => rewards.retain(|r| {
                r.points_cost <= member_points
                    && r.stock_available > 0
                    && meets_min_tier(&member_tier, &r.min_tier)
            }),
            "voucher" => rewards.retain(|r| r.reward_type == "VOUCHER"),
            "gift" => rewards.retain(|r| r.reward_type == "GIFT"),
            _ => {}
        }

        Ok(json!({
            "member_available_points": member_points,
            "member_tier": member_tier,
            "rewards": rewards
        }))
    })
    .await
}

pub async fn list_portal_rewards(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<RewardView>, AppError> {
    try_service("reward_catalog_service::list_portal_rewards", async {
        reward_repository::list_all_portal_rewards(&state.db, tenant_id).await
    })
    .await
}

pub async fn create_portal_reward(
    state: &AppState,
    tenant_id: Uuid,
    payload: UpsertRewardRequest,
) -> Result<RewardView, AppError> {
    try_service("reward_catalog_service::create_portal_reward", async {
        reward_repository::insert_reward(
            &state.db,
            tenant_id,
            &payload.code,
            &payload.name,
            &payload.description.unwrap_or_default(),
            &payload.reward_type,
            payload.discount_vnd.unwrap_or(0),
            payload.points_cost,
            &payload
                .min_tier
                .unwrap_or_else(|| "STANDARD".to_string())
                .to_uppercase(),
            payload.stock_total,
            payload.is_active.unwrap_or(true),
        )
        .await
    })
    .await
}

pub async fn update_portal_reward(
    state: &AppState,
    tenant_id: Uuid,
    reward_id: Uuid,
    payload: UpsertRewardRequest,
) -> Result<RewardView, AppError> {
    try_service("reward_catalog_service::update_portal_reward", async {
        reward_repository::update_reward(
            &state.db,
            tenant_id,
            reward_id,
            &payload.name,
            &payload.description.unwrap_or_default(),
            &payload.reward_type,
            payload.discount_vnd.unwrap_or(0),
            payload.points_cost,
            &payload
                .min_tier
                .unwrap_or_else(|| "STANDARD".to_string())
                .to_uppercase(),
            payload.stock_total,
            payload.is_active.unwrap_or(true),
        )
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.reward.update_not_found")))
    })
    .await
}

pub async fn delete_portal_reward(
    state: &AppState,
    tenant_id: Uuid,
    reward_id: Uuid,
) -> Result<(), AppError> {
    try_service("reward_catalog_service::delete_portal_reward", async {
        let affected =
            reward_repository::soft_delete_reward(&state.db, reward_id, tenant_id).await?;
        if affected == 0 {
            return Err(AppError::NotFound(ts("repo_reward_not_found")));
        }
        Ok(())
    })
    .await
}
