use chrono::Utc;
use sea_orm::{ConnectionTrait, IntoActiveModel, Set};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::member;
use crate::models::entities::prelude::Member;
use crate::models::member::MemberFullRow;
use crate::repositories::base_repository::BaseRepository;

pub async fn update_member_consent<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
    full_name: Option<&str>,
    phone: Option<&str>,
) -> Result<(), AppError> {
    let Some(existing) =
        BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, member_id).await?
    else {
        return Ok(());
    };
    let need_consent_ts = existing.consent_accepted_at.is_none();
    let mut active = existing.into_active_model();
    if need_consent_ts {
        active.consent_accepted_at = Set(Some(Utc::now()));
    }
    if let Some(name) = full_name {
        active.full_name = Set(name.to_owned());
    }
    if let Some(ph) = phone {
        active.phone = Set(Some(ph.to_owned()));
    }
    BaseRepository::<Member>::update(db, active).await?;
    Ok(())
}

pub async fn insert_member<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_code: &str,
    full_name: &str,
    phone: Option<&str>,
    tier: &str,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<Member>::create(
        db,
        member::ActiveModel {
            tenant_id: Set(tenant_id),
            member_code: Set(member_code.to_owned()),
            full_name: Set(full_name.to_owned()),
            phone: Set(phone.map(ToOwned::to_owned)),
            tier: Set(tier.to_owned()),
            consent_accepted_at: Set(Some(Utc::now())),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

pub async fn set_member_tier<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
    tier: &str,
) -> Result<(), AppError> {
    let Some(existing) =
        BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, member_id).await?
    else {
        return Ok(());
    };
    let mut active = existing.into_active_model();
    active.tier = Set(tier.to_owned());
    BaseRepository::<Member>::update(db, active).await?;
    Ok(())
}

pub async fn update_member_profile<C: ConnectionTrait>(
    db: &C,
    member_id: Uuid,
    tenant_id: Uuid,
    full_name: &str,
    phone: Option<&str>,
    tier: &str,
) -> Result<MemberFullRow, AppError> {
    let existing = BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, member_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_member_not_found")))?;
    let mut active = existing.into_active_model();
    active.full_name = Set(full_name.to_owned());
    active.phone = Set(phone.map(ToOwned::to_owned));
    active.tier = Set(tier.to_owned());
    let updated = BaseRepository::<Member>::update(db, active).await?;
    Ok(MemberFullRow::from(updated))
}

pub async fn mark_member_merged<C: ConnectionTrait>(
    db: &C,
    source_id: Uuid,
    target_id: Uuid,
    tenant_id: Uuid,
) -> Result<(), AppError> {
    let Some(existing) =
        BaseRepository::<Member>::find_by_id_scoped(db, tenant_id, source_id).await?
    else {
        return Ok(());
    };
    let mut active = existing.into_active_model();
    active.merged_into_member_id = Set(Some(target_id));
    active.is_active = Set(false);
    BaseRepository::<Member>::update(db, active).await?;
    Ok(())
}
