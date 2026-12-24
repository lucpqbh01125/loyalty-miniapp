use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::pagination::NormalizedPagination;
use crate::common::try_catch::try_service;
use crate::domain::ledger::{reconcile_member_ledger, LedgerRowForReconcile};
use crate::models::ledger::{LedgerEntryView, MemberReconcileDetail};
use crate::repositories::{loyalty_rule_repository, point_ledger_repository, store_repository};
use crate::services::loyalty_service::dtos::ledger_dto::{AppLedgerQuery, PortalLedgerQuery};
use crate::state::AppState;

pub async fn get_app_ledger(
    state: &AppState,
    tenant_id: Uuid,
    member_id: Uuid,
    query: AppLedgerQuery,
) -> Result<Value, AppError> {
    try_service("ledger_query_service::get_app_ledger", async {
        let category = query.category.unwrap_or_else(|| "all".to_string());
        let mut entries =
            point_ledger_repository::list_member_ledger(&state.db, tenant_id, member_id).await?;

        match category.as_str() {
            "earn" => entries.retain(|e| {
                matches!(
                    e.entry_type.as_str(),
                    "EARN_BILL"
                        | "WELCOME_BONUS"
                        | "MISSION_REWARD"
                        | "REFERRAL_BONUS"
                        | "MANUAL_ADJUST"
                ) && e.points_delta > 0
            }),
            "redeem" => entries.retain(|e| {
                matches!(
                    e.entry_type.as_str(),
                    "REDEEM_LOCK" | "REDEEM_COMMIT" | "REDEEM_RELEASE"
                )
            }),
            "other" => entries.retain(|e| {
                matches!(
                    e.entry_type.as_str(),
                    "REFUND_COMPENSATE" | "EXPIRE" | "MANUAL_ADJUST"
                )
            }),
            _ => {}
        }

        let rule = loyalty_rule_repository::load_active_rule(&state.db, tenant_id).await?;
        let stores = store_repository::list_active_public_stores(&state.db, tenant_id).await?;

        let tier_benefits = json!([
            {
                "tier": "STANDARD",
                "label": t("svc.tier.standard_label"),
                "min_points": 0,
                "multiplier": rule.to_rule_config().multiplier_for_tier("STANDARD"),
                "perks": [t("svc.tier.standard_perk_1"), t("svc.tier.standard_perk_2")]
            },
            {
                "tier": "GOLD",
                "label": t("svc.tier.gold_label"),
                "min_points": rule.to_tier_thresholds().gold,
                "multiplier": rule.to_rule_config().multiplier_for_tier("GOLD"),
                "perks": [
                    t("svc.tier.gold_perk_1"),
                    t("svc.tier.gold_perk_2"),
                    t("svc.tier.gold_perk_3")
                ]
            },
            {
                "tier": "DIAMOND",
                "label": t("svc.tier.diamond_label"),
                "min_points": rule.to_tier_thresholds().diamond,
                "multiplier": rule.to_rule_config().multiplier_for_tier("DIAMOND"),
                "perks": [
                    t("svc.tier.diamond_perk_1"),
                    t("svc.tier.diamond_perk_2"),
                    t("svc.tier.diamond_perk_3")
                ]
            }
        ]);

        Ok(json!({
            "entries": entries,
            "tier_benefits": tier_benefits,
            "stores": stores
        }))
    })
    .await
}

pub async fn get_portal_ledger(
    state: &AppState,
    tenant_id: Uuid,
    query: PortalLedgerQuery,
) -> Result<(Vec<LedgerEntryView>, NormalizedPagination, i64), AppError> {
    try_service("ledger_query_service::get_portal_ledger", async {
        let norm = query.pagination.normalized_with_default(30);
        let search = query
            .q
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{}%", s.to_lowercase()));
        let entry_type = query.entry_type.as_deref().filter(|s| !s.is_empty());

        let total = point_ledger_repository::count_portal_ledger(
            &state.db,
            tenant_id,
            query.member_id,
            entry_type,
            search.as_deref(),
        )
        .await?;

        let rows = point_ledger_repository::list_portal_ledger(
            &state.db,
            tenant_id,
            query.member_id,
            entry_type,
            search.as_deref(),
            norm.limit,
            norm.offset,
        )
        .await?;

        Ok((rows, norm, total))
    })
    .await
}

pub async fn reconcile_portal_ledger(state: &AppState, tenant_id: Uuid) -> Result<Value, AppError> {
    try_service("ledger_query_service::reconcile_portal_ledger", async {
        let members =
            point_ledger_repository::list_members_for_reconcile(&state.db, tenant_id).await?;
        let entries =
            point_ledger_repository::list_raw_ledger_for_reconcile(&state.db, tenant_id).await?;

        let mut details = Vec::with_capacity(members.len());
        let mut balanced_count = 0usize;
        let mut discrepancy_count = 0usize;
        let mut total_circulating_points = 0i64;
        let mut total_locked_points = 0i64;

        for m in members {
            total_circulating_points += m.available_points;
            total_locked_points += m.locked_points;

            let member_rows: Vec<LedgerRowForReconcile> = entries
                .iter()
                .filter(|e| e.member_id == m.id)
                .map(|e| LedgerRowForReconcile {
                    points_delta: e.points_delta,
                    locked_delta: e.locked_delta,
                    balance_after: e.balance_after,
                    locked_after: e.locked_after,
                })
                .collect();

            let res = reconcile_member_ledger(&member_rows, m.available_points, m.locked_points);
            if res.is_balanced {
                balanced_count += 1;
            } else {
                discrepancy_count += 1;
            }

            details.push(MemberReconcileDetail {
                member_id: m.id,
                member_code: m.member_code,
                full_name: m.full_name,
                result: res,
            });
        }

        Ok(json!({
            "total_members_checked": details.len(),
            "balanced_count": balanced_count,
            "discrepancy_count": discrepancy_count,
            "total_circulating_points": total_circulating_points,
            "total_locked_points": total_locked_points,
            "details": details
        }))
    })
    .await
}
