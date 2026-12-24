use chrono::{DateTime, Utc};
use sea_orm::sea_query::{Expr, Func};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbBackend, FromQueryResult, IntoActiveModel, JoinType,
    QueryFilter, QueryOrder, QuerySelect, RelationTrait, Set, Statement,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{Member, PosBill, PosBillItem};
use crate::models::entities::{member, pos_bill, pos_bill_item};
use crate::models::pos_bill::{ClaimableBillRow, LockedBillRow, PosBillItemView, PosBillView};
use crate::repositories::base_repository::BaseRepository;

#[derive(Debug, FromQueryResult)]
struct BonusSumRow {
    total: i64,
}

pub async fn list_pos_bills<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<PosBillView>, AppError> {
    let rows = BaseRepository::<PosBill>::query_for_tenant(tenant_id)
        .join(JoinType::LeftJoin, pos_bill::Relation::Member.def())
        .select_only()
        .column(pos_bill::Column::Id)
        .column(pos_bill::Column::StoreId)
        .column(pos_bill::Column::BillNumber)
        .column(pos_bill::Column::MemberId)
        .column_as(member::Column::FullName, "member_name")
        .column(member::Column::MemberCode)
        .column(pos_bill::Column::SubtotalVnd)
        .column(pos_bill::Column::DiscountVnd)
        .column(pos_bill::Column::TotalVnd)
        .column(pos_bill::Column::PaymentMethod)
        .column(pos_bill::Column::CashReceivedVnd)
        .column(pos_bill::Column::ChangeDueVnd)
        .column(pos_bill::Column::Note)
        .column(pos_bill::Column::PointsEarned)
        .column(pos_bill::Column::ClaimCode)
        .column(pos_bill::Column::ClaimablePoints)
        .column(pos_bill::Column::ClaimExpiresAt)
        .column(pos_bill::Column::ClaimedAt)
        .column(pos_bill::Column::Status)
        .column(pos_bill::Column::RefundReason)
        .column(pos_bill::Column::RefundedAt)
        .column(pos_bill::Column::CreatedAt)
        .order_by_desc(pos_bill::Column::CreatedAt)
        .order_by_desc(pos_bill::Column::Id)
        .limit(50)
        .into_model::<PosBillView>()
        .all(db)
        .await?;
    Ok(rows)
}

pub async fn list_bill_items_by_bill_ids<C: ConnectionTrait>(
    db: &C,
    bill_ids: &[Uuid],
) -> Result<Vec<PosBillItemView>, AppError> {
    if bill_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = BaseRepository::<PosBillItem>::query()
        .filter(pos_bill_item::Column::BillId.is_in(bill_ids.to_vec()))
        .all(db)
        .await?;
    Ok(rows.into_iter().map(PosBillItemView::from).collect())
}

pub async fn lock_bill_by_id<C: ConnectionTrait>(
    db: &C,
    bill_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<LockedBillRow>, AppError> {
    let row = BaseRepository::<PosBill>::lock_by_id_scoped(db, tenant_id, bill_id).await?;
    Ok(row.map(LockedBillRow::from))
}

pub async fn list_bill_item_quantities<C: ConnectionTrait>(
    db: &C,
    bill_id: Uuid,
) -> Result<Vec<(Option<Uuid>, i32)>, AppError> {
    let rows = BaseRepository::<PosBillItem>::query()
        .filter(pos_bill_item::Column::BillId.eq(bill_id))
        .all(db)
        .await?;
    Ok(rows.into_iter().map(|i| (i.sku_id, i.quantity)).collect())
}

pub async fn lock_member_available_points<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<i64, AppError> {
    let row = BaseRepository::<Member>::lock_by_id_scoped(db, tenant_id, member_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
    Ok(row.available_points)
}

pub async fn mark_bill_refunded<C: ConnectionTrait>(
    db: &C,
    bill_id: Uuid,
    reason: &str,
) -> Result<(), AppError> {
    let existing = BaseRepository::<PosBill>::find_by_id(db, bill_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_bill_not_found")))?;
    let mut active = existing.into_active_model();
    active.status = Set("REFUNDED".to_owned());
    active.refund_reason = Set(Some(reason.to_owned()));
    active.refunded_at = Set(Some(Utc::now()));
    active.claimable_points = Set(0);
    BaseRepository::<PosBill>::update(db, active).await?;
    Ok(())
}

pub async fn lock_unmerged_member_for_claim<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<(String, String, String)>, AppError> {
    let row = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::Id.eq(member_id))
        .filter(member::Column::MergedIntoMemberId.is_null())
        .lock_exclusive()
        .one(db)
        .await?;
    Ok(row.map(|m| (m.tier, m.full_name, m.member_code)))
}

pub async fn lock_bill_by_claim_code<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    claim_code_upper: &str,
) -> Result<Option<ClaimableBillRow>, AppError> {
    let row = BaseRepository::<PosBill>::query_for_tenant(tenant_id)
        .filter(Expr::expr(Func::upper(Expr::col(pos_bill::Column::ClaimCode))).eq(claim_code_upper))
        .lock_exclusive()
        .one(db)
        .await?;
    Ok(row.map(ClaimableBillRow::from))
}

pub async fn sum_bill_sku_bonus_points<C: ConnectionTrait>(
    db: &C,
    bill_id: Uuid,
) -> Result<i64, AppError> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT COALESCE(SUM(COALESCE(s.bonus_points, 0) * bi.quantity), 0)::bigint AS total
        FROM pos_bill_items bi
        LEFT JOIN skus s ON s.id = bi.sku_id
        WHERE bi.bill_id = $1
        "#,
        [bill_id.into()],
    );
    let row = BonusSumRow::find_by_statement(stmt).one(db).await?;
    Ok(row.map(|r| r.total).unwrap_or(0))
}

pub async fn mark_bill_claimed<C: ConnectionTrait>(
    db: &C,
    bill_id: Uuid,
    member_id: Uuid,
    points_earned: i64,
    claimed_at: DateTime<Utc>,
) -> Result<(), AppError> {
    let existing = BaseRepository::<PosBill>::find_by_id(db, bill_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_bill_not_found")))?;
    let mut active = existing.into_active_model();
    active.member_id = Set(Some(member_id));
    active.points_earned = Set(points_earned);
    active.claimable_points = Set(0);
    active.claimed_at = Set(Some(claimed_at));
    BaseRepository::<PosBill>::update(db, active).await?;
    Ok(())
}
