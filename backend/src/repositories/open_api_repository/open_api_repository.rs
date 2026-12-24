use chrono::Utc;
use sea_orm::sea_query::{Expr, Func};
use sea_orm::{
    ColumnTrait, Condition, ConnectionTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{IdempotencyRecord, Member, Reward};
use crate::models::entities::{idempotency_record, member, reward};
use crate::models::reward::RewardView;
use crate::repositories::base_repository::BaseRepository;

pub async fn find_member_for_open_api<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_code: Option<&str>,
    phone: Option<&str>,
) -> Result<Option<(Uuid, String, String, String, i64, i64)>, AppError> {
    let mut or_cond = Condition::any();
    if let Some(code) = member_code {
        or_cond = or_cond.add(
            Expr::expr(Func::upper(Expr::col(member::Column::MemberCode))).eq(code.to_uppercase()),
        );
    }
    if let Some(ph) = phone {
        or_cond = or_cond.add(member::Column::Phone.eq(ph));
    }
    if member_code.is_none() && phone.is_none() {
        return Ok(None);
    }

    let row = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::MergedIntoMemberId.is_null())
        .filter(or_cond)
        .one(db)
        .await?;
    Ok(row.map(|m| {
        (
            m.id,
            m.member_code,
            m.full_name,
            m.tier,
            m.available_points,
            m.locked_points,
        )
    }))
}

pub async fn find_member_by_phone<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    phone: &str,
) -> Result<Option<(Uuid, String, String, i64)>, AppError> {
    let row = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::Phone.eq(phone))
        .filter(member::Column::MergedIntoMemberId.is_null())
        .one(db)
        .await?;
    Ok(row.map(|m| (m.id, m.member_code, m.tier, m.available_points)))
}

pub async fn insert_open_api_member<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_code: &str,
    full_name: &str,
    phone: &str,
    zalo_user_id: Option<&str>,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<Member>::create(
        db,
        member::ActiveModel {
            tenant_id: Set(tenant_id),
            member_code: Set(member_code.to_owned()),
            full_name: Set(full_name.to_owned()),
            phone: Set(Some(phone.to_owned())),
            zalo_user_id: Set(zalo_user_id.map(ToOwned::to_owned)),
            tier: Set("STANDARD".to_owned()),
            consent_accepted_at: Set(Some(Utc::now())),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

pub async fn lock_idempotency_record<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    idempotency_key: &str,
) -> Result<Option<(String, i32, Value)>, AppError> {
    let row = BaseRepository::<IdempotencyRecord>::query_for_tenant(tenant_id)
        .filter(idempotency_record::Column::IdempotencyKey.eq(idempotency_key))
        .lock_exclusive()
        .one(db)
        .await?;
    Ok(row.map(|r| (r.request_hash, r.status_code, r.response_body)))
}

pub async fn insert_idempotency_record<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    idempotency_key: &str,
    endpoint: &str,
    request_hash: &str,
    status_code: i32,
    response_body: &Value,
) -> Result<(), AppError> {
    BaseRepository::<IdempotencyRecord>::create(
        db,
        idempotency_record::ActiveModel {
            tenant_id: Set(tenant_id),
            idempotency_key: Set(idempotency_key.to_owned()),
            endpoint: Set(endpoint.to_owned()),
            request_hash: Set(request_hash.to_owned()),
            status_code: Set(status_code),
            response_body: Set(response_body.clone()),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

pub async fn list_open_api_rewards<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<RewardView>, AppError> {
    let rows = BaseRepository::<Reward>::query_for_tenant(tenant_id)
        .filter(reward::Column::IsActive.eq(true))
        .order_by_asc(reward::Column::PointsCost)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(RewardView::from).collect())
}
