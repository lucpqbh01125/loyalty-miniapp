use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::try_catch::try_service;
use crate::domain::rule_engine::calculate_points;
use crate::repositories::{loyalty_rule_repository, pos_bill_repository};
use crate::services::pos_bill_service::dtos::pos_bill_dto::PreviewBillPointsRequest;
use crate::state::AppState;

pub async fn preview_bill_points(
    state: &AppState,
    tenant_id: Uuid,
    payload: PreviewBillPointsRequest,
) -> Result<Value, AppError> {
    try_service("bill_preview_service::preview_bill_points", async {
        let mut subtotal_vnd = 0i64;
        let mut sku_bonus_points = 0i64;
        for item in &payload.items {
            if item.quantity <= 0 {
                continue;
            }
            if let Some((unit_price, bonus_pts)) =
                pos_bill_repository::find_sku_price_and_bonus(&state.db, item.sku_id, tenant_id)
                    .await?
            {
                subtotal_vnd += unit_price * i64::from(item.quantity);
                sku_bonus_points += i64::from(bonus_pts.max(0)) * i64::from(item.quantity);
            }
        }

        let mut voucher_discount_vnd = 0i64;
        if let Some(code) = payload
            .voucher_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if let Some(disc) = pos_bill_repository::find_active_voucher_discount(
                &state.db,
                tenant_id,
                &code.to_uppercase(),
            )
            .await?
            {
                voucher_discount_vnd = disc;
            }
        }

        let total_discount =
            (payload.manual_discount_vnd.max(0) + voucher_discount_vnd).min(subtotal_vnd);
        let net_total_vnd = (subtotal_vnd - total_discount).max(0);

        let calculation = if let Some(mid) = payload.member_id {
            if let Some(member_tier) =
                pos_bill_repository::find_member_tier(&state.db, mid, tenant_id).await?
            {
                let rule = loyalty_rule_repository::load_active_rule(&state.db, tenant_id).await?;
                let campaigns = loyalty_rule_repository::load_active_multiplier_campaigns(
                    &state.db, tenant_id,
                )
                .await?;
                Some(calculate_points(
                    net_total_vnd,
                    &member_tier,
                    &rule.to_rule_config(),
                    &campaigns,
                ))
            } else {
                None
            }
        } else {
            None
        };

        let estimated_total_points = calculation
            .as_ref()
            .map(|c| c.final_points + sku_bonus_points)
            .unwrap_or(0);

        Ok(json!({
            "subtotal_vnd": subtotal_vnd,
            "voucher_discount_vnd": voucher_discount_vnd,
            "manual_discount_vnd": payload.manual_discount_vnd.max(0),
            "total_discount_vnd": total_discount,
            "total_vnd": net_total_vnd,
            "sku_bonus_points": sku_bonus_points,
            "estimated_total_points": estimated_total_points,
            "points_preview": calculation
        }))
    })
    .await
}
