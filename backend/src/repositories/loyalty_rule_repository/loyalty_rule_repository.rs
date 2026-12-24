use chrono::Utc;
use sea_orm::sea_query::Expr;
use sea_orm::{
    ColumnTrait, Condition, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::domain::rule_engine::ActiveMultiplierCampaign;
use crate::models::entities::prelude::{Campaign, LoyaltyRule};
use crate::models::entities::{campaign, loyalty_rule};
use crate::models::loyalty_rule::LoyaltyRuleRow;
use crate::repositories::base_repository::BaseRepository;

pub async fn load_active_rule<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<LoyaltyRuleRow, AppError> {
    let row = BaseRepository::<LoyaltyRule>::query_for_tenant(tenant_id)
        .filter(loyalty_rule::Column::IsActive.eq(true))
        .order_by_desc(loyalty_rule::Column::Version)
        .one(db)
        .await?;

    row.map(LoyaltyRuleRow::from)
        .ok_or_else(|| AppError::NotFound(ts("repo_active_rule_not_found")))
}

pub async fn load_active_multiplier_campaigns<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<ActiveMultiplierCampaign>, AppError> {
    let now = Utc::now();
    let rows = BaseRepository::<Campaign>::query_for_tenant(tenant_id)
        .filter(campaign::Column::CampaignType.eq("POINT_MULTIPLIER"))
        .filter(campaign::Column::IsActive.eq(true))
        .filter(
            Condition::any()
                .add(campaign::Column::StartsAt.is_null())
                .add(campaign::Column::StartsAt.lte(now)),
        )
        .filter(
            Condition::any()
                .add(campaign::Column::EndsAt.is_null())
                .add(campaign::Column::EndsAt.gte(now)),
        )
        .all(db)
        .await?;

    Ok(rows
        .into_iter()
        .map(|r| ActiveMultiplierCampaign {
            code: r.code,
            name: r.name,
            multiplier: r.multiplier,
        })
        .collect())
}

pub async fn list_rule_history<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<LoyaltyRuleRow>, AppError> {
    let rows = BaseRepository::<LoyaltyRule>::query_for_tenant(tenant_id)
        .order_by_desc(loyalty_rule::Column::Version)
        .limit(10)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(LoyaltyRuleRow::from).collect())
}

pub async fn deactivate_active_rules<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<(), AppError> {
    LoyaltyRule::update_many()
        .col_expr(loyalty_rule::Column::IsActive, Expr::value(false))
        .filter(loyalty_rule::Column::TenantId.eq(tenant_id))
        .filter(loyalty_rule::Column::IsActive.eq(true))
        .exec(db)
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_loyalty_rule<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    version: i32,
    vnd_per_point: i64,
    tier_multipliers: &Value,
    tier_thresholds: &Value,
    rounding_mode: &str,
    max_points_per_bill: Option<i64>,
    point_expiry_days: i32,
) -> Result<LoyaltyRuleRow, AppError> {
    let created = BaseRepository::<LoyaltyRule>::create(
        db,
        loyalty_rule::ActiveModel {
            tenant_id: Set(tenant_id),
            version: Set(version),
            vnd_per_point: Set(vnd_per_point),
            tier_multipliers: Set(tier_multipliers.clone()),
            tier_thresholds: Set(tier_thresholds.clone()),
            rounding_mode: Set(rounding_mode.to_owned()),
            max_points_per_bill: Set(max_points_per_bill),
            point_expiry_days: Set(point_expiry_days),
            is_active: Set(true),
            ..Default::default()
        },
    )
    .await?;
    Ok(LoyaltyRuleRow::from(created))
}
