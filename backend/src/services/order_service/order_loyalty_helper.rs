use chrono::{Duration, Utc};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use sea_orm::ConnectionTrait;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t_args;
use crate::common::try_catch::try_service;
use crate::domain::tier::{evaluate_tier, TierThresholds};
use crate::models::entities::order;
use crate::repositories::order_repository::order_crud_repo;
use crate::repositories::point_ledger_repository::ledger_write_repo;

pub async fn redeem_order_points<C: ConnectionTrait>(
    tx: &C,
    tenant_id: Uuid,
    member_id: Uuid,
    order_id: Uuid,
    order_code: &str,
    requested_points: i32,
    gross_total: Decimal,
) -> Result<(i32, Decimal), AppError> {
    try_service("order_loyalty_helper::redeem_order_points", async move {
        if requested_points <= 0 {
            return Ok((0, Decimal::ZERO));
        }
        let member = ledger_write_repo::lock_member_balance(tx, member_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Member not found".into()))?;
        let max_redeemable = (gross_total.to_i64().unwrap_or(0) / 100).max(0);
        let effective_points = i64::from(requested_points).min(max_redeemable);
        if member.available_points < effective_points {
            return Err(AppError::BadRequest("Insufficient loyalty points".into()));
        }
        if effective_points <= 0 {
            return Ok((0, Decimal::ZERO));
        }

        let rule = order_crud_repo::find_active_loyalty_rule(tx, tenant_id).await?;
        let thresholds = rule
            .map(|r| TierThresholds::from_json(&r.tier_thresholds))
            .unwrap_or_default();
        let current_tier = evaluate_tier(member.lifetime_points, &thresholds);
        let new_avail = member.available_points - effective_points;

        ledger_write_repo::update_member_balances(
            tx,
            member_id,
            tenant_id,
            new_avail,
            member.locked_points,
            member.lifetime_points,
            member.total_spent_vnd,
            current_tier,
        )
        .await?;
        ledger_write_repo::insert_ledger_entry(
            tx,
            tenant_id,
            member_id,
            "REDEEM_COMMIT",
            -effective_points,
            0,
            new_avail,
            member.locked_points,
            "ONLINE_ORDER",
            order_code,
            None,
            None,
            Some(&format!("order_redeem:{order_id}")),
            &t_args("svc.order.redeem_ledger_reason", &[order_code]),
            "CUSTOMER",
            &member_id.to_string(),
            None,
        )
        .await?;

        Ok((effective_points as i32, Decimal::from(effective_points * 100)))
    })
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn refund_order_points_and_stock<C: ConnectionTrait>(
    tx: &C,
    tenant_id: Uuid,
    order: &order::Model,
    actor_role: &str,
    actor_id: &str,
) -> Result<(), AppError> {
    try_service("order_loyalty_helper::refund_order_points_and_stock", async move {
        let items = order_crud_repo::list_items_for_orders(tx, &[order.id]).await?;
        for item in items {
            if let Some(inv) = order_crud_repo::lock_store_inventory(
                tx,
                tenant_id,
                order.store_id,
                item.sku_id,
            )
            .await?
            {
                let qty = inv.quantity;
                order_crud_repo::update_inventory_quantity(tx, inv, qty + item.quantity).await?;
            }
        }
        if order.points_redeemed > 0 {
            if let Some(m) =
                ledger_write_repo::lock_member_balance(tx, order.member_id, tenant_id).await?
            {
                let refund_pts = i64::from(order.points_redeemed);
                let new_avail = m.available_points + refund_pts;
                let rule = order_crud_repo::find_active_loyalty_rule(tx, tenant_id).await?;
                let thresholds = rule
                    .map(|r| TierThresholds::from_json(&r.tier_thresholds))
                    .unwrap_or_default();
                let current_tier = evaluate_tier(m.lifetime_points, &thresholds);
                ledger_write_repo::update_member_balances(
                    tx,
                    order.member_id,
                    tenant_id,
                    new_avail,
                    m.locked_points,
                    m.lifetime_points,
                    m.total_spent_vnd,
                    current_tier,
                )
                .await?;
                ledger_write_repo::insert_ledger_entry(
                    tx,
                    tenant_id,
                    order.member_id,
                    "REFUND_COMPENSATE",
                    refund_pts,
                    0,
                    new_avail,
                    m.locked_points,
                    "ONLINE_ORDER",
                    &order.order_code,
                    None,
                    None,
                    Some(&format!("order_cancel_refund:{}", order.id)),
                    &t_args("svc.order.cancel_refund_ledger_reason", &[&order.order_code]),
                    actor_role,
                    actor_id,
                    None,
                )
                .await?;
            }
        }
        Ok(())
    })
    .await
}

pub async fn award_order_points<C: ConnectionTrait>(
    tx: &C,
    tenant_id: Uuid,
    order: &order::Model,
    actor_role: &str,
    actor_id: &str,
) -> Result<i64, AppError> {
    try_service("order_loyalty_helper::award_order_points", async move {
        let total_vnd = order.total_amount.to_i64().unwrap_or(0).max(0);
        let rule = order_crud_repo::find_active_loyalty_rule(tx, tenant_id).await?;
        let (vnd_per_point, expiry_days, thresholds) = match rule {
            Some(r) => (
                r.vnd_per_point,
                r.point_expiry_days,
                TierThresholds::from_json(&r.tier_thresholds),
            ),
            None => (10_000, 365, TierThresholds::default()),
        };
        let points_earned = if vnd_per_point > 0 { total_vnd / vnd_per_point } else { 0 };

        if let Some(m) =
            ledger_write_repo::lock_member_balance(tx, order.member_id, tenant_id).await?
        {
            let new_avail = m.available_points + points_earned;
            let new_lifetime = m.lifetime_points + points_earned;
            let new_tier = evaluate_tier(new_lifetime, &thresholds);
            ledger_write_repo::update_member_balances(
                tx,
                order.member_id,
                tenant_id,
                new_avail,
                m.locked_points,
                new_lifetime,
                m.total_spent_vnd + total_vnd,
                new_tier,
            )
            .await?;
            if points_earned > 0 {
                let expires_at = Utc::now() + Duration::days(i64::from(expiry_days));
                ledger_write_repo::insert_ledger_entry(
                    tx,
                    tenant_id,
                    order.member_id,
                    "EARN_BILL",
                    points_earned,
                    0,
                    new_avail,
                    m.locked_points,
                    "ONLINE_ORDER",
                    &order.order_code,
                    None,
                    None,
                    Some(&format!("order_complete_earn:{}", order.id)),
                    &t_args("svc.order.earn_ledger_reason", &[&order.order_code]),
                    actor_role,
                    actor_id,
                    Some(expires_at),
                )
                .await?;
            }
        }
        Ok(points_earned)
    })
    .await
}
