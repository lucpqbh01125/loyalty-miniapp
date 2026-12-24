use axum::extract::State;
use axum::response::IntoResponse;

use crate::common::error::AppError;
use crate::common::i18n::t_args;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::loyalty_service;
use crate::services::loyalty_service::dtos::loyalty_rule_dto::{
    SimulateRuleRequest, UpdateRuleRequest,
};
use crate::state::AppState;

pub async fn get_portal_rules(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<impl IntoResponse, AppError> {
    try_controller("loyalty_rule_controller::get_portal_rules", async move {
        auth.require_admin()?;
        let data = loyalty_service::get_portal_rules(&state, auth.tenant_id()).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn update_portal_rules(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<UpdateRuleRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("loyalty_rule_controller::update_portal_rules", async move {
        auth.require_admin()?;
        let created = loyalty_service::update_portal_rules(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        let msg = t_args("ctrl.rule.published", &[&created.version.to_string()]);
        Ok(ApiResponse::success_with_message(msg, created))
    })
    .await
}

pub async fn simulate_portal_rules(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<SimulateRuleRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("loyalty_rule_controller::simulate_portal_rules", async move {
        auth.require_pos_or_admin()?;
        let calc =
            loyalty_service::simulate_portal_rules(&state, auth.tenant_id(), payload).await?;
        Ok(ApiResponse::success(calc))
    })
    .await
}
