use sea_orm::sea_query::{Expr, Func};
use sea_orm::{ColumnTrait, Condition, ConnectionTrait, QueryFilter, QueryOrder, QuerySelect};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::member;
use crate::models::entities::prelude::Member;
use crate::models::member::MemberFullRow;
use crate::repositories::base_repository::BaseRepository;

pub async fn find_member_full_by_id<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<MemberFullRow>, AppError> {
    let row = BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, member_id).await?;
    Ok(row.map(MemberFullRow::from))
}

pub async fn lock_member_full_by_id<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<MemberFullRow>, AppError> {
    let row = BaseRepository::<Member>::lock_by_id_scoped(db, tenant_id, member_id).await?;
    Ok(row.map(MemberFullRow::from))
}

pub async fn lock_unmerged_member_by_id<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<MemberFullRow>, AppError> {
    let row = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::Id.eq(member_id))
        .filter(member::Column::MergedIntoMemberId.is_null())
        .lock_exclusive()
        .one(db)
        .await?;
    Ok(row.map(MemberFullRow::from))
}

pub async fn lookup_pos_member<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    normalized: &str,
    like_pattern: &str,
) -> Result<Option<MemberFullRow>, AppError> {
    let row = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::MergedIntoMemberId.is_null())
        .filter(
            Condition::any()
                .add(Expr::expr(Func::lower(Expr::col(member::Column::MemberCode))).eq(normalized))
                .add(Expr::cust_with_values(
                    "LOWER(COALESCE(phone, '')) = $1",
                    [normalized],
                ))
                .add(Expr::cust_with_values(
                    "LOWER(full_name) LIKE $1",
                    [like_pattern],
                )),
        )
        .order_by_desc(member::Column::LifetimePoints)
        .one(db)
        .await?;
    Ok(row.map(MemberFullRow::from))
}

pub async fn find_member_by_phone<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    phone: &str,
) -> Result<Option<(Uuid, String)>, AppError> {
    let row = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::Phone.eq(phone))
        .filter(member::Column::MergedIntoMemberId.is_null())
        .one(db)
        .await?;
    Ok(row.map(|m| (m.id, m.member_code)))
}

pub async fn find_duplicate_phone_excluding<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    phone: &str,
    exclude_member_id: Uuid,
) -> Result<Option<(Uuid,)>, AppError> {
    let row = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::Phone.eq(phone))
        .filter(member::Column::Id.ne(exclude_member_id))
        .filter(member::Column::MergedIntoMemberId.is_null())
        .one(db)
        .await?;
    Ok(row.map(|m| (m.id,)))
}

pub async fn list_active_members_for_segment<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<MemberFullRow>, AppError> {
    let rows = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::MergedIntoMemberId.is_null())
        .filter(member::Column::IsActive.eq(true))
        .order_by_asc(member::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(MemberFullRow::from).collect())
}

pub async fn list_portal_members<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    tier: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<MemberFullRow>, AppError> {
    let mut query = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::MergedIntoMemberId.is_null());
    if let Some(t) = tier {
        query = query.filter(member::Column::Tier.eq(t));
    }
    if let Some(pattern) = search {
        query = query.filter(
            Condition::any()
                .add(Expr::cust_with_values("LOWER(full_name) LIKE $1", [pattern]))
                .add(Expr::cust_with_values(
                    "LOWER(member_code) LIKE $1",
                    [pattern],
                ))
                .add(Expr::cust_with_values(
                    "LOWER(COALESCE(phone, '')) LIKE $1",
                    [pattern],
                )),
        );
    }
    let rows = query
        .order_by_desc(member::Column::LifetimePoints)
        .order_by_desc(member::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(MemberFullRow::from).collect())
}
