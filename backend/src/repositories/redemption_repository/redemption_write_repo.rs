use chrono::{DateTime, Utc};
use sea_orm::{ConnectionTrait, IntoActiveModel, Set};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::models::entities::prelude::Redemption;
use crate::models::entities::redemption;
use crate::repositories::base_repository::BaseRepository;

#[allow(clippy::too_many_arguments)]
pub async fn insert_redemption<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    member_id: Uuid,
    reward_id: Uuid,
    one_time_code: &str,
    points_locked: i64,
    status: &str,
    expires_at: DateTime<Utc>,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<Redemption>::create(
        db,
        redemption::ActiveModel {
            tenant_id: Set(tenant_id),
            member_id: Set(member_id),
            reward_id: Set(reward_id),
            one_time_code: Set(one_time_code.to_owned()),
            points_locked: Set(points_locked),
            status: Set(status.to_owned()),
            expires_at: Set(expires_at),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

pub async fn update_redemption_status<C: ConnectionTrait>(
    db: &C,
    redemption_id: Uuid,
    status: &str,
) -> Result<(), AppError> {
    let existing = BaseRepository::<Redemption>::find_by_id(db, redemption_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_redemption_not_found")))?;
    let mut active = existing.into_active_model();
    active.status = Set(status.to_owned());
    BaseRepository::<Redemption>::update(db, active).await?;
    Ok(())
}

pub async fn mark_redemption_confirmed<C: ConnectionTrait>(
    db: &C,
    redemption_id: Uuid,
    status: &str,
    confirmed_at: DateTime<Utc>,
    store_id: Option<Uuid>,
    used_in_bill_id: Option<Uuid>,
) -> Result<(), AppError> {
    let existing = BaseRepository::<Redemption>::find_by_id(db, redemption_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("repo_redemption_not_found")))?;
    let mut active = existing.into_active_model();
    active.status = Set(status.to_owned());
    active.confirmed_at = Set(Some(confirmed_at));
    active.confirmed_store_id = Set(store_id);
    active.used_in_bill_id = Set(used_in_bill_id);
    BaseRepository::<Redemption>::update(db, active).await?;
    Ok(())
}
