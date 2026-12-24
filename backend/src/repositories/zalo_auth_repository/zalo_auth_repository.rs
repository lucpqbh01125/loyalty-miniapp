use chrono::Utc;
use sea_orm::{ColumnTrait, ConnectionTrait, IntoActiveModel, QueryFilter, QueryOrder, Set};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::auth::MemberSummary;
use crate::models::entities::prelude::{Member, Store, Tenant};
use crate::models::entities::{member, store, tenant};
use crate::repositories::base_repository::BaseRepository;

pub async fn find_active_tenant_by_id<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Option<(Uuid, String)>, AppError> {
    let row = BaseRepository::<Tenant>::query()
        .filter(tenant::Column::Id.eq(tenant_id))
        .filter(tenant::Column::IsActive.eq(true))
        .one(db)
        .await?;
    Ok(row.map(|t| (t.id, t.code)))
}

pub async fn find_first_active_tenant_id<C: ConnectionTrait>(
    db: &C,
) -> Result<Option<Uuid>, AppError> {
    let row = BaseRepository::<Tenant>::query()
        .filter(tenant::Column::IsActive.eq(true))
        .order_by_asc(tenant::Column::CreatedAt)
        .one(db)
        .await?;
    Ok(row.map(|t| t.id))
}

pub async fn fetch_tenant_code<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<String, AppError> {
    let row = BaseRepository::<Tenant>::find_by_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_tenant_not_found")))?;
    Ok(row.code)
}

pub async fn find_first_active_store_id<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let row = BaseRepository::<Store>::query_for_tenant(tenant_id)
        .filter(store::Column::IsActive.eq(true))
        .order_by_asc(store::Column::CreatedAt)
        .one(db)
        .await?;
    Ok(row.map(|s| s.id))
}

pub async fn find_member_summary_by_id<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<MemberSummary>, AppError> {
    let row = BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, member_id).await?;
    Ok(row.map(MemberSummary::from))
}

pub async fn find_first_member_summary<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Option<MemberSummary>, AppError> {
    let row = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::MergedIntoMemberId.is_null())
        .order_by_asc(member::Column::CreatedAt)
        .one(db)
        .await?;
    Ok(row.map(MemberSummary::from))
}

pub async fn find_member_by_zalo_user_id<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    zalo_user_id: &str,
) -> Result<Option<MemberSummary>, AppError> {
    let row = BaseRepository::<Member>::query_for_tenant(tenant_id)
        .filter(member::Column::ZaloUserId.eq(zalo_user_id))
        .filter(member::Column::MergedIntoMemberId.is_null())
        .one(db)
        .await?;
    Ok(row.map(MemberSummary::from))
}

pub async fn update_member_zalo_profile<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    zalo_name: &str,
    avatar_url: Option<&str>,
) -> Result<(), AppError> {
    let Some(existing) = BaseRepository::<Member>::find_by_id(db, member_id).await? else {
        return Ok(());
    };
    let mut active = existing.into_active_model();
    active.zalo_name = Set(Some(zalo_name.to_owned()));
    if let Some(url) = avatar_url {
        active.avatar_url = Set(Some(url.to_owned()));
    }
    BaseRepository::<Member>::update(db, active).await?;
    Ok(())
}

pub async fn insert_zalo_member<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_code: &str,
    zalo_user_id: &str,
    zalo_name: &str,
    avatar_url: Option<&str>,
) -> Result<MemberSummary, AppError> {
    let created = BaseRepository::<Member>::create(
        db,
        member::ActiveModel {
            tenant_id: Set(tenant_id),
            member_code: Set(member_code.to_owned()),
            zalo_user_id: Set(Some(zalo_user_id.to_owned())),
            zalo_name: Set(Some(zalo_name.to_owned())),
            avatar_url: Set(avatar_url.map(ToOwned::to_owned)),
            full_name: Set(zalo_name.to_owned()),
            tier: Set("STANDARD".to_owned()),
            ..Default::default()
        },
    )
    .await?;
    Ok(MemberSummary::from(created))
}

pub async fn insert_sandbox_member<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_code: &str,
    zalo_user_id: &str,
    zalo_name: &str,
    force_new_consent: bool,
) -> Result<MemberSummary, AppError> {
    let active = if force_new_consent {
        member::ActiveModel {
            tenant_id: Set(tenant_id),
            member_code: Set(member_code.to_owned()),
            zalo_user_id: Set(Some(zalo_user_id.to_owned())),
            zalo_name: Set(Some(zalo_name.to_owned())),
            full_name: Set(zalo_name.to_owned()),
            tier: Set("STANDARD".to_owned()),
            ..Default::default()
        }
    } else {
        member::ActiveModel {
            tenant_id: Set(tenant_id),
            member_code: Set(member_code.to_owned()),
            zalo_user_id: Set(Some(zalo_user_id.to_owned())),
            zalo_name: Set(Some(zalo_name.to_owned())),
            full_name: Set(zalo_name.to_owned()),
            phone: Set(Some("0908999089".to_owned())),
            tier: Set("GOLD".to_owned()),
            consent_accepted_at: Set(Some(Utc::now())),
            ..Default::default()
        }
    };
    let created = BaseRepository::<Member>::create(db, active).await?;
    Ok(MemberSummary::from(created))
}
