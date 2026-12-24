use chrono::{DateTime, Utc};
use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t_args;
use crate::common::tenant::resolve_store_id;
use crate::common::try_catch::try_service;
use crate::constants::events::{INVENTORY_UPDATED, POINTS_EARNED};
use crate::constants::status::BILL_COMPLETED;
use crate::repositories::{pos_bill_repository, tenant_repository};
use crate::services::pos_bill_service::bill_checkout_tx::{
    deduct_bill_items_in_tx, settle_bill_loyalty_in_tx,
};
use crate::services::pos_bill_service::dtos::pos_bill_dto::CreateBillRequest;
use crate::services::reward_service::confirm_redemption_tx;
use crate::services::workflow_service::dispatch_workflow_event;
use crate::state::AppState;

fn publish_pos_bill_events(state: &AppState, tenant_id: Uuid, store_id: Uuid, bill_json: &Value) {
    let bill_number = bill_json
        .get("bill_number")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    state.realtime.publish(
        INVENTORY_UPDATED,
        Some(tenant_id),
        None,
        json!({ "store_id": store_id, "bill_number": bill_number }),
    );
    if let Some(member_id) = bill_json
        .get("member_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
    {
        state.realtime.publish(
            POINTS_EARNED,
            Some(tenant_id),
            Some(member_id),
            json!({
                "bill_id": bill_json.get("bill_id"),
                "bill_number": bill_number,
                "total_vnd": bill_json.get("total_vnd"),
                "points_delta": bill_json.get("points_earned"),
                "available_after": bill_json.get("member_balance_after"),
                "tier_after": bill_json.get("member_tier_after"),
                "voucher_code": bill_json.get("voucher_code")
            }),
        );
    }
}

pub async fn create_pos_bill(
    state: &AppState,
    tenant_id: Uuid,
    claims_store_id: Option<Uuid>,
    actor_role: &str,
    actor_id: &str,
    payload: CreateBillRequest,
) -> Result<(String, Value), AppError> {
    try_service("bill_checkout_service::create_pos_bill", async {
        let store_id =
            resolve_store_id(&state.db, tenant_id, payload.store_id, claims_store_id).await?;

        let tx = state.db.begin().await?;
        let (line_items, subtotal_vnd, sku_bonus_points) =
            deduct_bill_items_in_tx(&tx, tenant_id, store_id, &payload.items).await?;

        let bill_count = pos_bill_repository::count_tenant_bills(&tx, tenant_id).await?;
        let tenant_code = tenant_repository::fetch_tenant_code(&tx, tenant_id).await?;
        let prefix: String = tenant_code.chars().take(2).collect();
        let bill_number = format!("BILL-{}-{:03}", prefix, 101 + bill_count);
        let bill_id = Uuid::new_v4();
        let now = Utc::now();

        let mut voucher_discount_vnd = 0i64;
        let mut confirmed_redemption_id: Option<Uuid> = None;
        let mut confirmed_redemption_code: Option<String> = None;
        if let Some(code) = payload
            .voucher_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let confirmed = confirm_redemption_tx(
                &tx,
                tenant_id,
                code,
                Some(store_id),
                Some(bill_id),
                actor_role,
                actor_id,
            )
            .await?;
            voucher_discount_vnd = confirmed.discount_vnd;
            confirmed_redemption_id = Some(confirmed.redemption_id);
            confirmed_redemption_code = Some(confirmed.one_time_code);
        }

        let total_discount =
            (payload.manual_discount_vnd.max(0) + voucher_discount_vnd).min(subtotal_vnd);
        let total_vnd = (subtotal_vnd - total_discount).max(0);
        let payment_method = payload
            .payment_method
            .as_deref()
            .unwrap_or("CASH")
            .trim()
            .to_uppercase();
        let bill_note: String = payload
            .note
            .as_deref()
            .unwrap_or("")
            .trim()
            .chars()
            .take(200)
            .collect();
        let cash_received_vnd = payload.cash_received_vnd.filter(|&v| v > 0);
        let change_due_vnd = cash_received_vnd.map(|received| (received - total_vnd).max(0));

        let loyalty = settle_bill_loyalty_in_tx(
            &tx,
            tenant_id,
            bill_id,
            &bill_number,
            payload.member_id,
            total_vnd,
            sku_bonus_points,
            actor_role,
            actor_id,
            now,
        )
        .await?;

        pos_bill_repository::insert_pos_bill(
            &tx,
            bill_id,
            tenant_id,
            store_id,
            &bill_number,
            payload.member_id,
            subtotal_vnd,
            total_discount,
            total_vnd,
            &payment_method,
            loyalty.points_earned,
            confirmed_redemption_id,
            &bill_note,
            cash_received_vnd,
            change_due_vnd,
            loyalty.claim_code.as_deref(),
            loyalty.claimable_points,
            loyalty.claim_expires_at,
        )
        .await?;

        let mut receipt_items = Vec::with_capacity(line_items.len());
        for (sku_id, sku_name, qty, unit_price, line_total, item_note) in &line_items {
            pos_bill_repository::insert_pos_bill_item(
                &tx,
                bill_id,
                *sku_id,
                sku_name,
                *qty,
                *unit_price,
                *line_total,
                item_note,
            )
            .await?;
            receipt_items.push(json!({
                "sku_id": sku_id, "sku_name": sku_name, "quantity": qty,
                "unit_price_vnd": unit_price, "line_total_vnd": line_total, "note": item_note
            }));
        }

        tx.commit().await?;

        let success_msg = if loyalty.points_earned > 0 {
            t_args(
                "svc.bill.completed_with_points",
                &[&bill_number, &loyalty.points_earned.to_string()],
            )
        } else if let Some(ref cc) = loyalty.claim_code {
            t_args(
                "svc.bill.completed_with_claim",
                &[&bill_number, cc, &loyalty.claimable_points.to_string()],
            )
        } else {
            t_args("svc.bill.completed", &[&bill_number])
        };

        let bill_json = json!({
            "id": bill_id, "bill_id": bill_id, "store_id": store_id, "bill_number": bill_number,
            "member_id": payload.member_id, "member_name": loyalty.member_name_out,
            "member_code": loyalty.member_code_out, "subtotal_vnd": subtotal_vnd,
            "discount_vnd": total_discount, "total_vnd": total_vnd, "payment_method": payment_method,
            "cash_received_vnd": cash_received_vnd, "change_due_vnd": change_due_vnd,
            "note": bill_note, "points_earned": loyalty.points_earned,
            "sku_bonus_points": sku_bonus_points, "claim_code": loyalty.claim_code,
            "claimable_points": loyalty.claimable_points, "claim_expires_at": loyalty.claim_expires_at,
            "claimed_at": Option::<DateTime<Utc>>::None, "voucher_code": confirmed_redemption_code,
            "status": BILL_COMPLETED, "created_at": now, "items": receipt_items,
            "calculation_trace": loyalty.calc_trace,
            "member_balance_after": loyalty.member_balance_after,
            "member_tier_after": loyalty.member_tier_after
        });

        publish_pos_bill_events(state, tenant_id, store_id, &bill_json);
        let _ = dispatch_workflow_event(
            state,
            tenant_id,
            "trigger.order_completed",
            &bill_id.to_string(),
            payload.member_id,
            json!({
                "external_order_id": bill_number,
                "amount_vnd": total_vnd,
                "store_id": store_id,
                "items": receipt_items
            }),
        )
        .await;
        if let Some(ref vcode) = confirmed_redemption_code {
            let _ = dispatch_workflow_event(
                state,
                tenant_id,
                "trigger.voucher_used",
                &format!("vch:{bill_id}:{vcode}"),
                payload.member_id,
                json!({ "voucher_code": vcode, "bill_id": bill_id }),
            )
            .await;
        }
        Ok((success_msg, bill_json))
    })
    .await
}
