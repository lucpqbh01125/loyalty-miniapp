use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::{BILL_REFUNDED, INVENTORY_UPDATED};
use crate::constants::status::{BILL_COMPLETED, BILL_REFUNDED as STATUS_BILL_REFUNDED};
use crate::domain::ledger::{compute_refund_compensation, ENTRY_REFUND_COMPENSATE};
use crate::repositories::pos_bill_repository;
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::pos_bill_service::dtos::pos_bill_dto::RefundBillRequest;
use crate::services::workflow_service::dispatch_workflow_event;
use crate::state::AppState;

pub async fn refund_pos_bill(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    bill_id: Uuid,
    payload: RefundBillRequest,
) -> Result<(String, Value), AppError> {
    try_service("bill_refund_service::refund_pos_bill", async {
        let tx = state.db.begin().await?;
        let bill = pos_bill_repository::lock_bill_by_id(&tx, bill_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_bill_not_found")))?;

        if bill.status == STATUS_BILL_REFUNDED {
            return Err(AppError::Conflict(ts("svc.bill.refund_already_done")));
        }

        let items = pos_bill_repository::list_bill_item_quantities(&tx, bill.id).await?;
        for (sku_opt, qty) in items {
            if let Some(sku_id) = sku_opt {
                pos_bill_repository::increment_store_inventory(
                    &tx,
                    qty,
                    bill.store_id,
                    sku_id,
                    tenant_id,
                )
                .await?;
            }
        }

        let mut compensated_delta = 0i64;
        let mut member_balance_after: Option<i64> = None;

        if let Some(member_id) = bill.member_id {
            if bill.points_earned > 0 {
                let current_avail =
                    pos_bill_repository::lock_member_available_points(&tx, member_id, tenant_id)
                        .await?;
                let (delta, shortfall) =
                    compute_refund_compensation(bill.points_earned, current_avail);
                compensated_delta = delta;
                let comp_reason = if shortfall > 0 {
                    t_args(
                        "svc.bill.refund_reason_shortfall",
                        &[&bill.bill_number, &payload.reason, &shortfall.to_string()],
                    )
                } else {
                    t_args(
                        "svc.bill.refund_reason",
                        &[&bill.bill_number, &payload.reason],
                    )
                };

                let res = append_ledger_and_update_member(
                    &tx,
                    LedgerAppendInput {
                        tenant_id,
                        member_id,
                        entry_type: ENTRY_REFUND_COMPENSATE,
                        points_delta: delta,
                        locked_delta: 0,
                        lifetime_delta: -bill.points_earned,
                        spent_delta_vnd: -bill.total_vnd,
                        ref_type: "POS_REFUND",
                        ref_id: &bill.bill_number,
                        rule_version: None,
                        calculation_trace: Some(
                            json!({ "original_points": bill.points_earned, "shortfall": shortfall }),
                        ),
                        idempotency_key: Some(&format!("pos_refund:{}", bill.id)),
                        reason: &comp_reason,
                        actor_role,
                        actor_id,
                        expires_at: None,
                    },
                )
                .await?;
                member_balance_after = Some(res.available_after);
            }
        }

        pos_bill_repository::mark_bill_refunded(&tx, bill.id, &payload.reason).await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "POS_BILL_REFUNDED",
            "POS_BILL",
            &bill.bill_number,
            &payload.reason,
            Some(json!({ "status": BILL_COMPLETED, "points_earned": bill.points_earned })),
            Some(json!({ "status": STATUS_BILL_REFUNDED, "compensated_delta": compensated_delta })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            INVENTORY_UPDATED,
            Some(tenant_id),
            None,
            json!({ "store_id": bill.store_id, "refunded_bill": bill.bill_number }),
        );
        if let Some(member_id) = bill.member_id {
            state.realtime.publish(
                BILL_REFUNDED,
                Some(tenant_id),
                Some(member_id),
                json!({
                    "bill_number": bill.bill_number,
                    "points_delta": compensated_delta,
                    "available_after": member_balance_after,
                    "reason": payload.reason
                }),
            );
        }

        let msg = t_args(
            "svc.bill.refund_success",
            &[&bill.bill_number, &compensated_delta.to_string()],
        );
        let _ = dispatch_workflow_event(
            state,
            tenant_id,
            "trigger.order_refunded",
            &format!("refund:{}", bill.id),
            bill.member_id,
            json!({
                "external_order_id": bill.bill_number,
                "original_points_earned": bill.points_earned,
                "compensated_points_delta": compensated_delta
            }),
        )
        .await;
        Ok((
            msg,
            json!({
                "bill_id": bill.id,
                "bill_number": bill.bill_number,
                "status": STATUS_BILL_REFUNDED,
                "compensated_points_delta": compensated_delta,
                "member_balance_after": member_balance_after
            }),
        ))
    })
    .await
}
