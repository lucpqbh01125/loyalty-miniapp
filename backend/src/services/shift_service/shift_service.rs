use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t, t_args, ts};
use crate::common::tenant::resolve_store_id;
use crate::common::try_catch::try_service;
use crate::constants::events::SHIFT_UPDATED;
use crate::constants::status::{SHIFT_CLOSED, SHIFT_OPEN};
use crate::models::pos_shift::PosShiftRow;
use crate::repositories::pos_shift_repository;
use crate::services::shift_service::dtos::shift_dto::{CloseShiftRequest, OpenShiftRequest};
use crate::state::AppState;

pub async fn open_pos_shift(
    state: &AppState,
    tenant_id: Uuid,
    claims_store_id: Option<Uuid>,
    actor_role: &str,
    actor_id: &str,
    payload: OpenShiftRequest,
) -> Result<PosShiftRow, AppError> {
    try_service("shift_service::open_pos_shift", async {
        let store_id =
            resolve_store_id(&state.db, tenant_id, payload.store_id, claims_store_id).await?;

        let tx = state.db.begin().await?;
        if let Some((_, code)) =
            pos_shift_repository::find_open_shift_code(&tx, tenant_id, store_id).await?
        {
            return Err(AppError::Conflict(t_args(
                "svc.shift.open_conflict",
                &[&code],
            )));
        }

        let shift_count = pos_shift_repository::count_shifts(&tx, tenant_id).await?;
        let shift_code = format!("SHF-{:03}", 101 + shift_count);
        let cashier_name = payload
            .cashier_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| t("svc.shift.default_cashier_name"))
            .to_string();
        let opening_cash = payload.opening_cash_vnd.max(0);
        let note = payload.note.unwrap_or_default().trim().to_string();

        let created = pos_shift_repository::insert_open_shift(
            &tx,
            tenant_id,
            store_id,
            &shift_code,
            &cashier_name,
            opening_cash,
            &note,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "POS_SHIFT_OPENED",
            "POS_SHIFT",
            &shift_code,
            &t_args(
                "svc.shift.audit_opened",
                &[&shift_code, &opening_cash.to_string(), &cashier_name],
            ),
            None,
            Some(json!({ "shift_code": shift_code, "opening_cash_vnd": opening_cash })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            SHIFT_UPDATED,
            Some(tenant_id),
            None,
            json!({ "store_id": store_id, "shift_code": created.shift_code, "status": SHIFT_OPEN }),
        );

        Ok(created)
    })
    .await
}

pub async fn close_pos_shift(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    shift_id: Uuid,
    payload: CloseShiftRequest,
) -> Result<PosShiftRow, AppError> {
    try_service("shift_service::close_pos_shift", async {
        let tx = state.db.begin().await?;
        let shift = pos_shift_repository::lock_shift_by_id(&tx, shift_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.shift.not_found")))?;

        if shift.status != SHIFT_OPEN {
            return Err(AppError::Conflict(ts("svc.shift.already_closed")));
        }

        let live = pos_shift_repository::compute_live_shift_totals(
            &tx,
            tenant_id,
            shift.store_id,
            shift.opened_at,
        )
        .await?;

        let expected_cash =
            (shift.opening_cash_vnd + live.cash_sales_vnd - live.refund_total_vnd).max(0);
        let counted_cash = payload.closing_cash_counted_vnd.max(0);
        let discrepancy = counted_cash - expected_cash;
        let next_note = payload
            .note
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&shift.note)
            .to_string();

        let closed = pos_shift_repository::close_shift(
            &tx,
            shift.id,
            expected_cash,
            counted_cash,
            discrepancy,
            live.cash_sales_vnd,
            live.qr_sales_vnd,
            live.refund_total_vnd,
            live.bills_count as i32,
            live.points_issued,
            &next_note,
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "POS_SHIFT_CLOSED",
            "POS_SHIFT",
            &closed.shift_code,
            &t_args(
                "svc.shift.audit_closed",
                &[
                    &closed.shift_code,
                    &counted_cash.to_string(),
                    &expected_cash.to_string(),
                    &discrepancy.to_string(),
                ],
            ),
            Some(json!({ "status": SHIFT_OPEN })),
            Some(json!({
                "status": SHIFT_CLOSED,
                "expected_cash_vnd": expected_cash,
                "counted_cash_vnd": counted_cash,
                "discrepancy_vnd": discrepancy,
                "bills_count": closed.bills_count
            })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            SHIFT_UPDATED,
            Some(tenant_id),
            None,
            json!({
                "store_id": closed.store_id,
                "shift_code": closed.shift_code,
                "status": SHIFT_CLOSED,
                "discrepancy_vnd": discrepancy
            }),
        );

        Ok(closed)
    })
    .await
}
