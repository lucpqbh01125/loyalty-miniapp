use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::try_catch::try_service;
use crate::models::pos_bill::PosBillItemView;
use crate::repositories::pos_bill_repository;
use crate::state::AppState;

pub async fn list_pos_bills(state: &AppState, tenant_id: Uuid) -> Result<Vec<Value>, AppError> {
    try_service("bill_query_service::list_pos_bills", async {
        let bills = pos_bill_repository::list_pos_bills(&state.db, tenant_id).await?;
        let bill_ids: Vec<Uuid> = bills.iter().map(|b| b.id).collect();
        let items: Vec<PosBillItemView> = if bill_ids.is_empty() {
            Vec::new()
        } else {
            pos_bill_repository::list_bill_items_by_bill_ids(&state.db, &bill_ids).await?
        };

        Ok(bills
            .into_iter()
            .map(|b| {
                let b_items: Vec<&PosBillItemView> =
                    items.iter().filter(|i| i.bill_id == b.id).collect();
                json!({
                    "id": b.id, "store_id": b.store_id, "bill_number": b.bill_number,
                    "member_id": b.member_id, "member_name": b.member_name, "member_code": b.member_code,
                    "subtotal_vnd": b.subtotal_vnd, "discount_vnd": b.discount_vnd, "total_vnd": b.total_vnd,
                    "payment_method": b.payment_method, "cash_received_vnd": b.cash_received_vnd,
                    "change_due_vnd": b.change_due_vnd, "note": b.note, "points_earned": b.points_earned,
                    "claim_code": b.claim_code, "claimable_points": b.claimable_points,
                    "claim_expires_at": b.claim_expires_at, "claimed_at": b.claimed_at,
                    "status": b.status, "refund_reason": b.refund_reason, "refunded_at": b.refunded_at,
                    "created_at": b.created_at, "items": b_items
                })
            })
            .collect())
    })
    .await
}
