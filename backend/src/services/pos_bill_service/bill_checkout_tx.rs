use chrono::{DateTime, Duration, Utc};
use sea_orm::DatabaseTransaction;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::domain::ledger::ENTRY_EARN_BILL;
use crate::domain::rule_engine::calculate_points;
use crate::repositories::{loyalty_rule_repository, pos_bill_repository};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;
use crate::services::pos_bill_service::dtos::pos_bill_dto::BillItemInput;

pub type DeductedLineItem = (Uuid, String, i32, i64, i64, String);

pub struct LoyaltySettlement {
    pub points_earned: i64,
    pub calc_trace: Option<Value>,
    pub member_balance_after: Option<i64>,
    pub member_tier_after: Option<String>,
    pub member_name_out: Option<String>,
    pub member_code_out: Option<String>,
    pub claim_code: Option<String>,
    pub claimable_points: i64,
    pub claim_expires_at: Option<DateTime<Utc>>,
}

pub async fn deduct_bill_items_in_tx(
    tx: &DatabaseTransaction,
    tenant_id: Uuid,
    store_id: Uuid,
    items: &[BillItemInput],
) -> Result<(Vec<DeductedLineItem>, i64, i64), AppError> {
    try_service("bill_checkout_tx::deduct_bill_items_in_tx", async {
        if items.is_empty() {
            return Err(AppError::Validation(ts("val.pos_bill.items_required")));
        }

        let mut line_items = Vec::new();
        let mut subtotal_vnd = 0i64;
        let mut sku_bonus_points = 0i64;

        for item in items {
            if item.quantity <= 0 {
                return Err(AppError::Validation(ts("val.pos_bill.item_qty_positive")));
            }

            let (sku_id, sku_name, unit_price, bonus_pts) =
                pos_bill_repository::find_active_sku_for_bill(tx, item.sku_id, tenant_id)
                    .await?
                    .ok_or_else(|| AppError::NotFound(ts("repo_sku_not_found")))?;

            let current_stock =
                pos_bill_repository::lock_store_inventory_qty(tx, store_id, sku_id, tenant_id)
                    .await?
                    .unwrap_or(0);

            if current_stock < item.quantity {
                return Err(AppError::Conflict(t_args(
                    "svc.bill.insufficient_stock",
                    &[
                        &sku_name,
                        &current_stock.to_string(),
                        &item.quantity.to_string(),
                    ],
                )));
            }

            pos_bill_repository::decrement_store_inventory(
                tx,
                item.quantity,
                store_id,
                sku_id,
                tenant_id,
            )
            .await?;

            let line_total = unit_price * i64::from(item.quantity);
            let item_note = item.note.trim().chars().take(120).collect::<String>();
            subtotal_vnd += line_total;
            sku_bonus_points += i64::from(bonus_pts.max(0)) * i64::from(item.quantity);
            line_items.push((
                sku_id,
                sku_name,
                item.quantity,
                unit_price,
                line_total,
                item_note,
            ));
        }

        Ok((line_items, subtotal_vnd, sku_bonus_points))
    })
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn settle_bill_loyalty_in_tx(
    tx: &DatabaseTransaction,
    tenant_id: Uuid,
    bill_id: Uuid,
    bill_number: &str,
    member_id_opt: Option<Uuid>,
    total_vnd: i64,
    sku_bonus_points: i64,
    actor_role: &str,
    actor_id: &str,
    now: DateTime<Utc>,
) -> Result<LoyaltySettlement, AppError> {
    try_service("bill_checkout_tx::settle_bill_loyalty_in_tx", async {
        let mut settlement = LoyaltySettlement {
            points_earned: 0,
            calc_trace: None,
            member_balance_after: None,
            member_tier_after: None,
            member_name_out: None,
            member_code_out: None,
            claim_code: None,
            claimable_points: 0,
            claim_expires_at: None,
        };

        if let Some(member_id) = member_id_opt {
            let member_info =
                pos_bill_repository::lock_member_for_bill(tx, member_id, tenant_id).await?;
            settlement.member_name_out = Some(member_info.1);
            settlement.member_code_out = Some(member_info.2);
            let rule = loyalty_rule_repository::load_active_rule(tx, tenant_id).await?;
            let campaigns =
                loyalty_rule_repository::load_active_multiplier_campaigns(tx, tenant_id).await?;
            let calc = calculate_points(
                total_vnd,
                &member_info.0,
                &rule.to_rule_config(),
                &campaigns,
            );
            let points_earned = calc.final_points + sku_bonus_points;
            let mut trace_val = serde_json::to_value(&calc).unwrap_or_else(|_| json!({}));
            if let Some(obj) = trace_val.as_object_mut() {
                obj.insert("sku_bonus_points".to_string(), json!(sku_bonus_points));
                obj.insert("total_with_sku_bonus".to_string(), json!(points_earned));
            }

            let ledger_reason = if sku_bonus_points > 0 {
                t_args(
                    "svc.bill.earn_reason_with_bonus",
                    &[bill_number, &sku_bonus_points.to_string()],
                )
            } else {
                t_args("svc.bill.earn_reason", &[bill_number])
            };
            let ledger_res = append_ledger_and_update_member(
                tx,
                LedgerAppendInput {
                    tenant_id,
                    member_id,
                    entry_type: ENTRY_EARN_BILL,
                    points_delta: points_earned,
                    locked_delta: 0,
                    lifetime_delta: points_earned,
                    spent_delta_vnd: total_vnd,
                    ref_type: "POS_BILL",
                    ref_id: bill_number,
                    rule_version: Some(rule.version),
                    calculation_trace: Some(trace_val.clone()),
                    idempotency_key: Some(&format!("pos_bill:{bill_id}")),
                    reason: &ledger_reason,
                    actor_role,
                    actor_id,
                    expires_at: Some(now + Duration::days(i64::from(rule.point_expiry_days))),
                },
            )
            .await?;

            settlement.points_earned = points_earned;
            settlement.calc_trace = Some(trace_val);
            settlement.member_balance_after = Some(ledger_res.available_after);
            settlement.member_tier_after = Some(ledger_res.tier_after);
        } else if total_vnd > 0 || sku_bonus_points > 0 {
            let rule = loyalty_rule_repository::load_active_rule(tx, tenant_id).await?;
            let campaigns =
                loyalty_rule_repository::load_active_multiplier_campaigns(tx, tenant_id).await?;
            let calc = calculate_points(total_vnd, "STANDARD", &rule.to_rule_config(), &campaigns);
            let guest_claim_pts = calc.final_points + sku_bonus_points;
            if guest_claim_pts > 0 {
                let short_hex = &Uuid::new_v4().to_string().replace('-', "")[..6].to_uppercase();
                settlement.claim_code = Some(format!("CLM-{short_hex}"));
                settlement.claimable_points = guest_claim_pts;
                settlement.claim_expires_at = Some(now + Duration::hours(48));
            }
        }

        Ok(settlement)
    })
    .await
}
