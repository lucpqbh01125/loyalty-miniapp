use chrono::Utc;
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::PLATFORM_UPDATED;
use crate::constants::plans::PLAN_BASIC;
use crate::repositories::{platform_repository, pos_connector_repository};
use crate::services::open_api_service::dtos::open_api_dto::OpenTransactionRequest;
use crate::services::open_api_service::{self, OpenTransactionOutcome};
use crate::services::platform_service::dtos::platform_dto::SimulatePosOrderRequest;
use crate::state::AppState;

pub async fn simulate_pos_connector_order(
    state: &AppState,
    payload: SimulatePosOrderRequest,
) -> Result<(String, Value), AppError> {
    try_service("platform_pos_sim_service::simulate_pos_connector_order", async {
        let connector =
            pos_connector_repository::find_connector_by_id(&state.db, payload.connector_id)
                .await?
                .ok_or_else(|| AppError::NotFound(ts("svc.platform.connector_not_found")))?;

        if !connector.is_active || !connector.sync_bills {
            return Err(AppError::Forbidden(ts("svc.platform.connector_paused")));
        }

        let tx = state.db.begin().await?;
        let tenant = platform_repository::lock_tenant_by_id(&tx, connector.tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;
        tx.rollback().await?;

        if !tenant.is_active {
            return Err(AppError::Forbidden(ts("svc.platform.tenant_suspended")));
        }
        if tenant.saas_plan == PLAN_BASIC {
            return Err(AppError::Forbidden(ts("basic_plan_no_open_api")));
        }
        if !tenant.open_api_enabled {
            return Err(AppError::Forbidden(ts("platform_open_api_disabled")));
        }
        if tenant.expires_at.is_some_and(|exp| exp < Utc::now()) {
            return Err(AppError::Forbidden(ts("platform_subscription_expired")));
        }

        let order_id = payload
            .external_order_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(|| {
                format!(
                    "{}-{}",
                    connector.vendor,
                    Uuid::new_v4().to_string().replace('-', "")[..6].to_uppercase()
                )
            });

        let idem_key = format!("hub-{}-{}", connector.connector_code, Uuid::new_v4());
        let outcome = open_api_service::open_create_transaction(
            state,
            tenant.id,
            &tenant.code,
            idem_key,
            OpenTransactionRequest {
                member_code: payload.member_code,
                phone: payload.phone,
                external_order_id: order_id,
                amount_vnd: payload.amount_vnd,
                store_code: None,
                pos_vendor: Some(connector.vendor.clone()),
                connector_code: Some(connector.connector_code.clone()),
                customer_name: None,
                auto_enroll: connector.sync_members,
            },
        )
        .await?;

        state
            .realtime
            .publish(PLATFORM_UPDATED, None, None, json!({ "connector_id": connector.id }));

        let (points_earned, body) = match outcome {
            OpenTransactionOutcome::Created {
                points_earned,
                body,
            } => (points_earned, body),
            OpenTransactionOutcome::Replayed { body, .. } => (0, body),
        };

        let msg = t_args(
            "ctrl.platform.sim_order_ok",
            &[&connector.vendor, &points_earned.to_string()],
        );
        Ok((msg, body))
    })
    .await
}
