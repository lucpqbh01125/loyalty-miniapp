use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::WHITELABEL_UPDATED;
use crate::constants::plans::{PLAN_BASIC, PLAN_BUSINESS, PLAN_ENTERPRISE};
use crate::constants::roles::ROLE_PLATFORM_ADMIN;
use crate::repositories::tenant_repository;
use crate::services::tenant_service::dtos::tenant_dto::UpdateWhitelabelRequest;
use crate::state::AppState;

pub async fn update_portal_whitelabel(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    payload: UpdateWhitelabelRequest,
) -> Result<Value, AppError> {
    try_service("whitelabel_service::update_portal_whitelabel", async {
        let tx = state.db.begin().await?;
        let current = tenant_repository::fetch_whitelabel_and_plan(&tx, tenant_id).await?;

        let next_plan = if actor_role == ROLE_PLATFORM_ADMIN {
            match payload.saas_plan {
                Some(p) => {
                    let up = p.trim().to_uppercase();
                    if !matches!(up.as_str(), PLAN_BASIC | PLAN_BUSINESS | PLAN_ENTERPRISE) {
                        return Err(AppError::Validation(ts("svc.tenant.plan_invalid")));
                    }
                    up
                }
                None => current.1.clone(),
            }
        } else {
            current.1.clone()
        };

        let brand_name = payload
            .whitelabel_config
            .get("brand_name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());

        tenant_repository::update_whitelabel(
            &tx,
            tenant_id,
            brand_name,
            &payload.whitelabel_config,
            &next_plan,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "WHITELABEL_UPDATED",
            "TENANT",
            &tenant_id.to_string(),
            t("svc.tenant.audit_whitelabel"),
            Some(current.0),
            Some(payload.whitelabel_config.clone()),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            WHITELABEL_UPDATED,
            Some(tenant_id),
            None,
            json!({
                "whitelabel_config": payload.whitelabel_config,
                "saas_plan": next_plan
            }),
        );

        Ok(json!({
            "tenant_id": tenant_id,
            "whitelabel_config": payload.whitelabel_config,
            "saas_plan": next_plan
        }))
    })
    .await
}
