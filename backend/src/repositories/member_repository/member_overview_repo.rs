use chrono::{Duration, Utc};
use sea_orm::sea_query::Expr;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbBackend, FromQueryResult, JoinType, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, RelationTrait, Statement,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{
    Campaign, PointLedgerEntry, PosBill, Redemption, Reward,
};
use crate::models::entities::{
    campaign, member, point_ledger_entry, pos_bill, redemption, reward,
};
use crate::models::ledger::LedgerEntryView;
use crate::models::member::{
    ActiveCampaignRow, FeaturedRewardRow, MemberBillBrief, MemberRedemptionBrief, MemberVoucherRow,
};
use crate::repositories::base_repository::BaseRepository;

#[derive(Debug, FromQueryResult)]
struct SumRow {
    total: i64,
}

pub async fn count_member_ledger_by_type<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
    entry_type: &str,
) -> Result<i64, AppError> {
    let count = BaseRepository::<PointLedgerEntry>::query_for_tenant(tenant_id)
        .filter(point_ledger_entry::Column::MemberId.eq(member_id))
        .filter(point_ledger_entry::Column::EntryType.eq(entry_type))
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn find_active_welcome_campaign<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Option<(String, String, i64)>, AppError> {
    let row = BaseRepository::<Campaign>::query_for_tenant(tenant_id)
        .filter(campaign::Column::CampaignType.eq("WELCOME_BONUS"))
        .filter(campaign::Column::IsActive.eq(true))
        .filter(campaign::Column::BonusPoints.gt(0))
        .order_by_asc(campaign::Column::CreatedAt)
        .one(db)
        .await?;
    Ok(row.map(|c| (c.code, c.name, c.bonus_points)))
}

pub async fn list_featured_rewards<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<FeaturedRewardRow>, AppError> {
    let rows = BaseRepository::<Reward>::query_for_tenant(tenant_id)
        .filter(reward::Column::IsActive.eq(true))
        .order_by_asc(reward::Column::PointsCost)
        .limit(6)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(FeaturedRewardRow::from).collect())
}

pub async fn list_affordable_rewards<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    max_points: i64,
) -> Result<Vec<FeaturedRewardRow>, AppError> {
    let rows = BaseRepository::<Reward>::query_for_tenant(tenant_id)
        .filter(reward::Column::IsActive.eq(true))
        .filter(Expr::cust("(stock_total - stock_reserved) > 0"))
        .filter(reward::Column::PointsCost.lte(max_points))
        .order_by(
            Expr::cust("CASE WHEN reward_type = 'VOUCHER' THEN 0 ELSE 1 END"),
            sea_orm::Order::Asc,
        )
        .order_by_desc(reward::Column::PointsCost)
        .limit(8)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(FeaturedRewardRow::from).collect())
}

pub async fn list_active_campaigns<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<ActiveCampaignRow>, AppError> {
    let rows = BaseRepository::<Campaign>::query_for_tenant(tenant_id)
        .filter(campaign::Column::IsActive.eq(true))
        .order_by_asc(campaign::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(ActiveCampaignRow::from).collect())
}

pub async fn sum_expiring_soon_points<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<i64, AppError> {
    let now = Utc::now();
    let until = now + Duration::days(60);
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT COALESCE(SUM(points_delta), 0)::bigint AS total
        FROM point_ledger_entries
        WHERE tenant_id = $1 AND member_id = $2
          AND points_delta > 0
          AND expires_at IS NOT NULL
          AND expires_at BETWEEN $3 AND $4
        "#,
        [tenant_id.into(), member_id.into(), now.into(), until.into()],
    );
    let row = SumRow::find_by_statement(stmt).one(db).await?;
    Ok(row.map(|r| r.total).unwrap_or(0))
}

pub async fn count_reserved_wallet<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<i64, AppError> {
    let count = BaseRepository::<Redemption>::query_for_tenant(tenant_id)
        .filter(redemption::Column::MemberId.eq(member_id))
        .filter(redemption::Column::Status.eq("RESERVED"))
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn list_member_active_vouchers<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<MemberVoucherRow>, AppError> {
    let rows = BaseRepository::<Redemption>::query_for_tenant(tenant_id)
        .filter(redemption::Column::MemberId.eq(member_id))
        .filter(redemption::Column::Status.eq("RESERVED"))
        .filter(redemption::Column::ExpiresAt.gt(Utc::now()))
        .join(JoinType::InnerJoin, redemption::Relation::Reward.def())
        .select_only()
        .column_as(redemption::Column::Id, "redemption_id")
        .column(redemption::Column::OneTimeCode)
        .column_as(reward::Column::Name, "reward_name")
        .column(reward::Column::RewardType)
        .column(reward::Column::DiscountVnd)
        .column(redemption::Column::PointsLocked)
        .column(redemption::Column::ExpiresAt)
        .order_by_desc(redemption::Column::CreatedAt)
        .into_model::<MemberVoucherRow>()
        .all(db)
        .await?;
    Ok(rows)
}

pub async fn list_member_recent_ledger<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<LedgerEntryView>, AppError> {
    let rows = BaseRepository::<PointLedgerEntry>::query_for_tenant(tenant_id)
        .filter(point_ledger_entry::Column::MemberId.eq(member_id))
        .join(
            JoinType::InnerJoin,
            point_ledger_entry::Relation::Member.def(),
        )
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
        .order_by_desc(point_ledger_entry::Column::CreatedAt)
        .order_by_desc(point_ledger_entry::Column::Id)
        .limit(50)
        .into_model::<LedgerEntryView>()
        .all(db)
        .await?;
    Ok(rows)
}

pub async fn list_member_recent_redemptions<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<MemberRedemptionBrief>, AppError> {
    let rows = BaseRepository::<Redemption>::query_for_tenant(tenant_id)
        .filter(redemption::Column::MemberId.eq(member_id))
        .join(JoinType::InnerJoin, redemption::Relation::Reward.def())
        .select_only()
        .column(redemption::Column::Id)
        .column(redemption::Column::OneTimeCode)
        .column_as(reward::Column::Name, "reward_name")
        .column(redemption::Column::PointsLocked)
        .column(redemption::Column::Status)
        .column(redemption::Column::CreatedAt)
        .order_by_desc(redemption::Column::CreatedAt)
        .limit(30)
        .into_model::<MemberRedemptionBrief>()
        .all(db)
        .await?;
    Ok(rows)
}

pub async fn list_member_recent_bills<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<MemberBillBrief>, AppError> {
    let rows = BaseRepository::<PosBill>::query_for_tenant(tenant_id)
        .filter(pos_bill::Column::MemberId.eq(member_id))
        .order_by_desc(pos_bill::Column::CreatedAt)
        .limit(30)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(MemberBillBrief::from).collect())
}
