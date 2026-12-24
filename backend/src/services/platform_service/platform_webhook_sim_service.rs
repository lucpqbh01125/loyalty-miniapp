use sea_orm::TransactionTrait;
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::constants::plans::PLAN_BASIC;
use crate::domain::pos_adapter::build_sample_vendor_webhook;
use crate::repositories::{platform_repository, pos_connector_repository};
use crate::services::platform_service::dtos::pos_webhook_dto::SimulateNativeWebhookRequest;
use crate::services::platform_service::platform_webhook_service::process_normalized_webhook;
use crate::state::AppState;

pub async fn simulate_native_pos_webhook(
    state: &AppState,
    connector_id: Uuid,
    payload: SimulateNativeWebhookRequest,
) -> Result<(String, Value), AppError> {
    try_service("platform_webhook_sim_service::simulate_native_pos_webhook", async {
        let conn = pos_connector_repository::find_connector_by_id(&state.db, connector_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.platform.connector_not_found")))?;

        if !conn.is_active {
            return Err(AppError::Forbidden(ts("svc.platform.connector_paused")));
        }

        let tx = state.db.begin().await?;
        let tenant = platform_repository::lock_tenant_by_id(&tx, conn.tenant_id)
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

        let raw_json = if let Some(custom) = payload.raw_payload {
            custom
        } else {
            let is_refund = payload
                .event_type
                .as_deref()
                .is_some_and(|e| e.eq_ignore_ascii_case("ORDER_REFUNDED"));
            let order_id = payload
                .external_order_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| {
                    format!(
                        "{}-{}",
                        conn.vendor,
                        Uuid::new_v4().to_string().replace('-', "")[..6].to_uppercase()
                    )
                });
            let phone = payload
                .phone
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("0912345678");
            let name = payload
                .customer_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Nguyen Minh Anh");
            let amount = payload.amount_vnd.unwrap_or(280_000).max(10_000);
            build_sample_vendor_webhook(&conn.vendor, is_refund, &order_id, amount, phone, name)
        };

        process_normalized_webhook(
            state,
            tenant.id,
            &tenant.code,
            Some(conn.id),
            &conn.connector_code,
            &conn.vendor,
            conn.sync_bills,
            conn.sync_refunds,
            conn.sync_members,
            &raw_json,
        )
        .await
    })
    .await
}
