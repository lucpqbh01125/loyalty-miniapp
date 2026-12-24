use sea_orm::sea_query::Expr;
use sea_orm::{
    ColumnTrait, Condition, ConnectionTrait, JoinType, Order, PaginatorTrait, QueryFilter,
    QueryOrder, QuerySelect, RelationTrait, Select,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{Member, PointLedgerEntry};
use crate::models::entities::{member, point_ledger_entry};
use crate::models::ledger::{LedgerEntryView, MemberForReconcile, RawLedgerForReconcile};
use crate::repositories::base_repository::BaseRepository;

fn portal_ledger_base_query(
    tenant_id: Uuid,
    member_id: Option<Uuid>,
    entry_type: Option<&str>,
    search: Option<&str>,
) -> Select<PointLedgerEntry> {
    let mut query = BaseRepository::<PointLedgerEntry>::query_for_tenant(tenant_id).join(
        JoinType::InnerJoin,
        point_ledger_entry::Relation::Member.def(),
    );
    if let Some(mid) = member_id {
        query = query.filter(point_ledger_entry::Column::MemberId.eq(mid));
    }
    if let Some(et) = entry_type {
        query = query.filter(point_ledger_entry::Column::EntryType.eq(et));
    }
    if let Some(pattern) = search {
        query = query.filter(
            Condition::any()
                .add(Expr::cust_with_values(
                    "LOWER(members.full_name) LIKE $1",
                    [pattern],
                ))
                .add(Expr::cust_with_values(
                    "LOWER(members.member_code) LIKE $1",
                    [pattern],
                ))
                .add(Expr::cust_with_values(
                    "LOWER(point_ledger_entries.ref_id) LIKE $1",
                    [pattern],
                ))
                .add(Expr::cust_with_values(
                    "LOWER(point_ledger_entries.reason) LIKE $1",
                    [pattern],
                )),
        );
    }
    query
}

fn select_ledger_entry_columns(select: Select<PointLedgerEntry>) -> Select<PointLedgerEntry> {
    select
        .select_only()
        .column(point_ledger_entry::Column::Id)
        .column(point_ledger_entry::Column::MemberId)
        .column(member::Column::MemberCode)
        .column_as(member::Column::FullName, "member_name")
        .column(point_ledger_entry::Column::EntryType)
        .column(point_ledger_entry::Column::PointsDelta)
        .column(point_ledger_entry::Column::LockedDelta)
        .column(point_ledger_entry::Column::BalanceAfter)
        .column(point_ledger_entry::Column::LockedAfter)
        .column(point_ledger_entry::Column::RefType)
        .column(point_ledger_entry::Column::RefId)
        .column(point_ledger_entry::Column::RuleVersion)
        .column(point_ledger_entry::Column::CalculationTrace)
        .column(point_ledger_entry::Column::Reason)
        .column(point_ledger_entry::Column::ActorRole)
        .column(point_ledger_entry::Column::ExpiresAt)
        .column(point_ledger_entry::Column::CreatedAt)
}

pub async fn list_member_ledger<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<LedgerEntryView>, AppError> {
    let base = BaseRepository::<PointLedgerEntry>::query_for_tenant(tenant_id)
        .filter(point_ledger_entry::Column::MemberId.eq(member_id))
        .join(
            JoinType::InnerJoin,
            point_ledger_entry::Relation::Member.def(),
        );
    let rows = select_ledger_entry_columns(base)
        .order_by_desc(point_ledger_entry::Column::CreatedAt)
        .order_by(Expr::cust("point_ledger_entries.ctid"), Order::Desc)
        .limit(100)
        .into_model::<LedgerEntryView>()
        .all(db)
        .await?;
    Ok(rows)
}

pub async fn count_portal_ledger<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Option<Uuid>,
    entry_type: Option<&str>,
    search: Option<&str>,
) -> Result<i64, AppError> {
    let count = portal_ledger_base_query(tenant_id, member_id, entry_type, search)
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn list_portal_ledger<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Option<Uuid>,
    entry_type: Option<&str>,
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<LedgerEntryView>, AppError> {
    let base = portal_ledger_base_query(tenant_id, member_id, entry_type, search);
    let rows = select_ledger_entry_columns(base)
        .order_by_desc(point_ledger_entry::Column::CreatedAt)
        .order_by(Expr::cust("point_ledger_entries.ctid"), Order::Desc)
        .limit(limit.max(1) as u64)
        .offset(offset.max(0) as u64)
        .into_model::<LedgerEntryView>()
        .all(db)
        .await?;
    Ok(rows)
}

pub async fn list_members_for_reconcile<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<MemberForReconcile>, AppError> {
    let rows = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .order_by_asc(member::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(MemberForReconcile::from).collect())
}

pub async fn list_raw_ledger_for_reconcile<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<RawLedgerForReconcile>, AppError> {
    let rows = BaseRepository::<PointLedgerEntry>::query_for_tenant(tenant_id)
        .order_by_asc(point_ledger_entry::Column::CreatedAt)
        .order_by(Expr::cust("point_ledger_entries.ctid"), Order::Asc)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(RawLedgerForReconcile::from).collect())
}
