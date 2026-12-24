use chrono::NaiveDate;
use sea_orm::sea_query::{Expr, Func};
use sea_orm::{
    ColumnTrait, ConnectionTrait, IntoActiveModel, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::{Member, MemberCheckin};
use crate::models::entities::{member, member_checkin};
use crate::repositories::base_repository::BaseRepository;

pub async fn list_recent_checkins<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<Vec<(NaiveDate, i32, i64)>, AppError> {
    let rows = BaseRepository::<MemberCheckin>::query_for_tenant(tenant_id)
        .filter(member_checkin::Column::MemberId.eq(member_id))
        .order_by_desc(member_checkin::Column::CheckinDate)
        .limit(14)
        .all(db)
        .await?;
    Ok(rows
        .into_iter()
        .map(|r| (r.checkin_date, r.streak_days, r.points_awarded))
        .collect())
}

pub async fn count_member_checkins<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<i64, AppError> {
    let count = BaseRepository::<MemberCheckin>::query_for_tenant(tenant_id)
        .filter(member_checkin::Column::MemberId.eq(member_id))
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn find_checkin_on_date<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
    date: NaiveDate,
) -> Result<Option<(Uuid,)>, AppError> {
    let row = BaseRepository::<MemberCheckin>::query_for_tenant(tenant_id)
        .filter(member_checkin::Column::MemberId.eq(member_id))
        .filter(member_checkin::Column::CheckinDate.eq(date))
        .one(db)
        .await?;
    Ok(row.map(|r| (r.id,)))
}

pub async fn find_streak_on_date<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
    date: NaiveDate,
) -> Result<Option<i32>, AppError> {
    let row = BaseRepository::<MemberCheckin>::query_for_tenant(tenant_id)
        .filter(member_checkin::Column::MemberId.eq(member_id))
        .filter(member_checkin::Column::CheckinDate.eq(date))
        .one(db)
        .await?;
    Ok(row.map(|r| r.streak_days))
}

pub async fn insert_checkin<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
    date: NaiveDate,
    streak_days: i32,
    points_awarded: i64,
) -> Result<(), AppError> {
    BaseRepository::<MemberCheckin>::create(
        db,
        member_checkin::ActiveModel {
            tenant_id: Set(tenant_id),
            member_id: Set(member_id),
            checkin_date: Set(date),
            streak_days: Set(streak_days),
            points_awarded: Set(points_awarded),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

pub async fn count_referrals_by_inviter<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    inviter_id: Uuid,
) -> Result<i64, AppError> {
    let count = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::ReferredByMemberId.eq(inviter_id))
        .count(db)
        .await?;
    Ok(count as i64)
}

pub async fn lock_invitee_for_referral<C: ConnectionTrait>(
    db: &C,
    invitee_id: Uuid,
    tenant_id: Uuid,
) -> Result<(String, String, Option<Uuid>), AppError> {
    let row = BaseRepository::<Member>::lock_by_id_scoped(db, tenant_id, invitee_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
    Ok((row.member_code, row.full_name, row.referred_by_member_id))
}

pub async fn lock_inviter_by_code<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code_upper: &str,
) -> Result<Option<(Uuid, String, String)>, AppError> {
    let row = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(Expr::expr(Func::upper(Expr::col(member::Column::MemberCode))).eq(code_upper))
        .filter(member::Column::MergedIntoMemberId.is_null())
        .lock_exclusive()
        .one(db)
        .await?;
    Ok(row.map(|r| (r.id, r.member_code, r.full_name)))
}

pub async fn set_member_referred_by<C: ConnectionTrait>(
    db: &C,
    invitee_id: Uuid,
    inviter_id: Uuid,
) -> Result<(), AppError> {
    let existing = BaseRepository::<Member>::find_by_id(db, invitee_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
    let mut active = existing.into_active_model();
    active.referred_by_member_id = Set(Some(inviter_id));
    BaseRepository::<Member>::update(db, active).await?;
    Ok(())
}
