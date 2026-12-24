use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::auth::sha256_hex;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::PLATFORM_UPDATED;
use crate::constants::plans::PLAN_BASIC;
use crate::domain::pos_adapter::{normalize_vendor_webhook, PosWebhookAction};
use crate::domain::workflow_eval::extract_webhook_order_enrichment;
use crate::repositories::{pos_webhook_repository, tenant_repository};
use crate::services::open_api_service::dtos::open_api_dto::{
    OpenRefundRequest, OpenTransactionRequest,
};
use crate::services::open_api_service::{self, OpenTransactionOutcome};
use crate::services::workflow_service::dispatch_workflow_event;
use crate::state::AppState;

#[allow(clippy::too_many_arguments)]
pub(crate) async fn process_normalized_webhook(
    state: &AppState,
    tenant_id: Uuid,
    tenant_code: &str,
    connector_id: Option<Uuid>,
    connector_code: &str,
    vendor: &str,
    sync_bills: bool,
    sync_refunds: bool,
    sync_members: bool,
    raw_payload: &Value,
) -> Result<(String, Value), AppError> {
    let normalized = normalize_vendor_webhook(vendor, raw_payload)
        .map_err(|key| AppError::Validation(ts(key)))?;
    let norm_json = serde_json::to_value(&normalized).unwrap_or_else(|_| json!({}));

    let (status_str, points_delta, msg, result_body) = match normalized.action {
        PosWebhookAction::OrderPaid => {
            if !sync_bills {
                return Err(AppError::Forbidden(ts("svc.platform.connector_paused")));
            }
            let outcome = open_api_service::open_create_transaction(
                state,
                tenant_id,
                tenant_code,
                normalized.idempotency_key.clone(),
                OpenTransactionRequest {
                    member_code: normalized.member_code.clone(),
                    phone: normalized.phone.clone(),
                    external_order_id: normalized.external_order_id.clone(),
                    amount_vnd: normalized.amount_vnd,
                    store_code: None,
                    pos_vendor: Some(vendor.to_uppercase()),
                    connector_code: Some(connector_code.to_uppercase()),
                    customer_name: normalized.customer_name.clone(),
                    auto_enroll: sync_members,
                },
            )
            .await?;

            match outcome {
                OpenTransactionOutcome::Created {
                    points_earned,
                    body,
                } => (
                    "PROCESSED",
                    points_earned,
                    t_args("ctrl.webhook.processed_earn", &[vendor, &points_earned.to_string()]),
                    body,
                ),
                OpenTransactionOutcome::Replayed { body, .. } => {
                    ("REPLAYED", 0, t_args("ctrl.webhook.replayed", &[vendor]), body)
                }
            }
        }
        PosWebhookAction::OrderRefunded => {
            if !sync_refunds {
                return Err(AppError::Forbidden(ts("svc.webhook.refund_disabled")));
            }
            let deduct = normalized
                .points_to_deduct
                .unwrap_or_else(|| (normalized.amount_vnd / 10_000).max(1));
            let reason = t_args("svc.webhook.refund_reason_auto", &[vendor, &normalized.external_order_id]);
            let (replayed, body) = open_api_service::open_refund_transaction(
                state,
                tenant_id,
                tenant_code,
                normalized.idempotency_key.clone(),
                OpenRefundRequest {
                    member_code: normalized.member_code.clone(),
                    phone: normalized.phone.clone(),
                    external_order_id: normalized.external_order_id.clone(),
                    points_to_deduct: deduct,
                    reason: Some(reason),
                },
            )
            .await?;
            let pts = body
                .get("points_deducted")
                .and_then(|v| v.as_i64())
                .map(|p| -p)
                .unwrap_or(0);
            if replayed {
                ("REPLAYED", 0, t_args("ctrl.webhook.replayed", &[vendor]), body)
            } else {
                (
                    "PROCESSED",
                    pts,
                    t_args("ctrl.webhook.processed_refund", &[vendor, &normalized.external_order_id]),
                    body,
                )
            }
        }
    };

    let resolved_member_code = result_body
        .get("member_code")
        .and_then(|v| v.as_str())
        .or(normalized.member_code.as_deref());

    let log_row = pos_webhook_repository::insert_webhook_log(
        &state.db,
        tenant_id,
        connector_id,
        connector_code,
        vendor,
        normalized.action.as_str(),
        &normalized.external_order_id,
        normalized.phone.as_deref(),
        resolved_member_code,
        normalized.amount_vnd,
        points_delta,
        status_str,
        "",
        raw_payload,
        &norm_json,
    )
    .await?;

    state.realtime.publish(
        PLATFORM_UPDATED,
        None,
        None,
        json!({ "webhook_log_id": log_row.id, "vendor": vendor }),
    );

    if status_str == "PROCESSED" {
        let (branch_code, items) = extract_webhook_order_enrichment(vendor, raw_payload);
        let trig = match normalized.action {
            PosWebhookAction::OrderPaid => "trigger.order_completed",
            PosWebhookAction::OrderRefunded => "trigger.order_refunded",
        };
        let mid = result_body
            .get("member_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok());
        let _ = dispatch_workflow_event(
            state,
            tenant_id,
            trig,
            &normalized.idempotency_key,
            mid,
            json!({
                "external_order_id": normalized.external_order_id,
                "amount_vnd": normalized.amount_vnd,
                "pos_vendor": vendor,
                "store_code": branch_code,
                "items": items
            }),
        )
        .await;
    }

    Ok((
        msg,
        json!({
            "webhook_log_id": log_row.id,
            "process_status": status_str,
            "vendor": vendor,
            "connector_code": connector_code,
            "points_delta": points_delta,
            "raw_payload": raw_payload,
            "normalized_payload": norm_json,
            "transaction": result_body
        }),
    ))
}

pub async fn ingest_public_pos_webhook(
    state: &AppState,
    vendor: String,
    connector_code: String,
    api_key: String,
    raw_payload: Value,
) -> Result<(String, Value), AppError> {
    try_service("platform_webhook_service::ingest_public_pos_webhook", async {
        let key_hash = sha256_hex(api_key.trim());
        let tenant = tenant_repository::find_active_tenant_by_api_key_hash(&state.db, &key_hash)
            .await?
            .ok_or_else(|| AppError::Unauthorized(ts("invalid_api_key")))?;

        if tenant.saas_plan == PLAN_BASIC {
            return Err(AppError::Forbidden(ts("basic_plan_no_open_api")));
        }
        if !tenant.open_api_enabled {
            return Err(AppError::Forbidden(ts("platform_open_api_disabled")));
        }
        if tenant.expires_at.is_some_and(|exp| exp < Utc::now()) {
            return Err(AppError::Forbidden(ts("platform_subscription_expired")));
        }

        let conn = pos_webhook_repository::find_connector_by_tenant_and_code(
            &state.db,
            tenant.id,
            &connector_code,
        )
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.platform.connector_not_found")))?;

        if !conn.is_active {
            return Err(AppError::Forbidden(ts("svc.platform.connector_paused")));
        }

        let v_up = vendor.trim().to_uppercase();
        let target_vendor = if v_up.is_empty() { conn.vendor.clone() } else { v_up };
        process_normalized_webhook(
            state,
            tenant.id,
            &tenant.code,
            Some(conn.id),
            &conn.connector_code,
            &target_vendor,
            conn.sync_bills,
            conn.sync_refunds,
            conn.sync_members,
            &raw_payload,
        )
        .await
    })
    .await
}
