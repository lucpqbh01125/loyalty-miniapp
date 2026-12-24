use chrono::{DateTime, Utc};
use sea_orm::{ConnectionTrait, IntoActiveModel, Set};
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{Member, PointLedgerEntry};
use crate::models::entities::point_ledger_entry;
use crate::models::ledger::LockedMemberBalance;
use crate::repositories::base_repository::BaseRepository;

pub async fn lock_member_balance<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<LockedMemberBalance>, AppError> {
    let row = BaseRepository::<Member>::lock_by_id_scoped(db, tenant_id, member_id).await?;
    Ok(row.map(LockedMemberBalance::from))
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_ledger_entry<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
    entry_type: &str,
    points_delta: i64,
    locked_delta: i64,
    balance_after: i64,
    locked_after: i64,
    ref_type: &str,
    ref_id: &str,
    rule_version: Option<i32>,
    calculation_trace: Option<Value>,
    idempotency_key: Option<&str>,
    reason: &str,
    actor_role: &str,
    actor_id: &str,
    expires_at: Option<DateTime<Utc>>,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<PointLedgerEntry>::create(
        db,
        point_ledger_entry::ActiveModel {
            tenant_id: Set(tenant_id),
            member_id: Set(member_id),
            entry_type: Set(entry_type.to_owned()),
            points_delta: Set(points_delta),
            locked_delta: Set(locked_delta),
            balance_after: Set(balance_after),
            locked_after: Set(locked_after),
            ref_type: Set(ref_type.to_owned()),
            ref_id: Set(ref_id.to_owned()),
            rule_version: Set(rule_version),
            calculation_trace: Set(calculation_trace),
            idempotency_key: Set(idempotency_key.map(ToOwned::to_owned)),
            reason: Set(reason.to_owned()),
            actor_role: Set(actor_role.to_owned()),
            actor_id: Set(actor_id.to_owned()),
            expires_at: Set(expires_at),
            created_at: Set(Utc::now()),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

#[allow(clippy::too_many_arguments)]
pub async fn update_member_balances<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
    available_points: i64,
    locked_points: i64,
    lifetime_points: i64,
    total_spent_vnd: i64,
    tier: &str,
) -> Result<(), AppError> {
    let existing = BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, member_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
    let mut active = existing.into_active_model();
    active.available_points = Set(available_points);
    active.locked_points = Set(locked_points);
    active.lifetime_points = Set(lifetime_points);
    active.total_spent_vnd = Set(total_spent_vnd);
    active.tier = Set(tier.to_owned());
    BaseRepository::<Member>::update(db, active).await?;
    Ok(())
}
