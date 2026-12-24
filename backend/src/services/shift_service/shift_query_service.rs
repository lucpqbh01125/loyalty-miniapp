use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::tenant::resolve_store_id;
use crate::common::try_catch::try_service;
use crate::models::pos_shift::PosShiftRow;
use crate::repositories::pos_shift_repository;
use crate::services::shift_service::dtos::shift_dto::ShiftStoreQuery;
use crate::state::AppState;

pub async fn get_current_pos_shift(
    state: &AppState,
    tenant_id: Uuid,
    claims_store_id: Option<Uuid>,
    query: ShiftStoreQuery,
) -> Result<Value, AppError> {
    try_service("shift_query_service::get_current_pos_shift", async {
        let store_id =
            resolve_store_id(&state.db, tenant_id, query.store_id, claims_store_id).await?;
        let open_shift =
            pos_shift_repository::find_open_shift(&state.db, tenant_id, store_id).await?;

        if let Some(shift) = open_shift {
            let live = pos_shift_repository::compute_live_shift_totals(
                &state.db,
                tenant_id,
                store_id,
                shift.opened_at,
            )
            .await?;
            let expected_cash_vnd =
                (shift.opening_cash_vnd + live.cash_sales_vnd - live.refund_total_vnd).max(0);
            return Ok(json!({
                "has_open_shift": true,
                "store_id": store_id,
                "shift": {
                    "id": shift.id,
                    "store_id": shift.store_id,
                    "shift_code": shift.shift_code,
                    "cashier_name": shift.cashier_name,
                    "status": shift.status,
                    "opening_cash_vnd": shift.opening_cash_vnd,
                    "cash_sales_vnd": live.cash_sales_vnd,
                    "qr_sales_vnd": live.qr_sales_vnd,
                    "refund_total_vnd": live.refund_total_vnd,
                    "bills_count": live.bills_count,
                    "points_issued": live.points_issued,
                    "expected_cash_vnd": expected_cash_vnd,
                    "note": shift.note,
                    "opened_at": shift.opened_at
                }
            }));
        }

        Ok(json!({
            "has_open_shift": false,
            "store_id": store_id,
            "shift": Option::<PosShiftRow>::None
        }))
    })
    .await
}

pub async fn list_pos_shifts(
    state: &AppState,
    tenant_id: Uuid,
    query: ShiftStoreQuery,
) -> Result<Vec<PosShiftRow>, AppError> {
    try_service("shift_query_service::list_pos_shifts", async {
        pos_shift_repository::list_shifts(&state.db, tenant_id, query.store_id).await
    })
    .await
}
