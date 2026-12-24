use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::t_args;
use crate::common::try_catch::try_service;
use crate::domain::rule_engine::{calculate_points, PointsCalculation, RoundingMode};
use crate::models::loyalty_rule::LoyaltyRuleRow;
use crate::repositories::loyalty_rule_repository;
use crate::services::loyalty_service::dtos::loyalty_rule_dto::{
    SimulateRuleRequest, UpdateRuleRequest,
};
use crate::state::AppState;

pub async fn get_portal_rules(state: &AppState, tenant_id: Uuid) -> Result<Value, AppError> {
    try_service("loyalty_rule_service::get_portal_rules", async {
        let active_rule = loyalty_rule_repository::load_active_rule(&state.db, tenant_id).await?;
        let history = loyalty_rule_repository::list_rule_history(&state.db, tenant_id).await?;
        Ok(json!({ "active_rule": active_rule, "history": history }))
    })
    .await
}

pub async fn update_portal_rules(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    payload: UpdateRuleRequest,
) -> Result<LoyaltyRuleRow, AppError> {
    try_service("loyalty_rule_service::update_portal_rules", async {
        let rounding = RoundingMode::from_db_str(&payload.rounding_mode);

        let tx = state.db.begin().await?;
        let current = loyalty_rule_repository::load_active_rule(&tx, tenant_id).await?;
        let next_version = current.version + 1;
        let thresholds = payload
            .tier_thresholds
            .unwrap_or_else(|| current.tier_thresholds.clone());

        loyalty_rule_repository::deactivate_active_rules(&tx, tenant_id).await?;

        let created = loyalty_rule_repository::insert_loyalty_rule(
            &tx,
            tenant_id,
            next_version,
            payload.vnd_per_point,
            &payload.tier_multipliers,
            &thresholds,
            rounding.as_db_str(),
            payload.max_points_per_bill,
            payload.point_expiry_days,
        )
        .await?;

        let next_v = next_version.to_string();
        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "RULE_ENGINE_UPDATED",
            "LOYALTY_RULE",
            &created.id.to_string(),
            &t_args("svc.rule.audit_published", &[&next_v]),
            Some(json!({ "version": current.version, "vnd_per_point": current.vnd_per_point })),
            Some(json!({ "version": created.version, "vnd_per_point": created.vnd_per_point, "rounding_mode": created.rounding_mode })),
        )
        .await?;

        tx.commit().await?;
        Ok(created)
    })
    .await
}

pub async fn simulate_portal_rules(
    state: &AppState,
    tenant_id: Uuid,
    payload: SimulateRuleRequest,
) -> Result<PointsCalculation, AppError> {
    try_service("loyalty_rule_service::simulate_portal_rules", async {
        let rule_row = loyalty_rule_repository::load_active_rule(&state.db, tenant_id).await?;
        let mut cfg = rule_row.to_rule_config();
        if let Some(v) = payload.override_vnd_per_point {
            if v > 0 {
                cfg.vnd_per_point = v;
            }
        }
        if let Some(m) = payload.override_tier_multipliers {
            cfg.tier_multipliers = m;
        }
        if let Some(r) = payload.override_rounding_mode {
            cfg.rounding_mode = RoundingMode::from_db_str(&r);
        }
        if payload.override_max_points_per_bill.is_some() {
            cfg.max_points_per_bill = payload.override_max_points_per_bill;
        }

        let campaigns = if payload.apply_active_campaigns {
            loyalty_rule_repository::load_active_multiplier_campaigns(&state.db, tenant_id).await?
        } else {
            Vec::new()
        };

        Ok(calculate_points(
            payload.amount_vnd,
            &payload.tier.to_uppercase(),
            &cfg,
            &campaigns,
        ))
    })
    .await
}
