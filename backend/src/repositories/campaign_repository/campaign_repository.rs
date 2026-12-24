use rust_decimal::Decimal;
use sea_orm::{ConnectionTrait, IntoActiveModel, QueryOrder, Set};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::campaign::CampaignView;
use crate::models::entities::campaign;
use crate::models::entities::prelude::Campaign;
use crate::repositories::base_repository::BaseRepository;

pub async fn list_campaigns<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<CampaignView>, AppError> {
    let rows = BaseRepository::<Campaign>::query_for_tenant(tenant_id)
        .order_by_desc(campaign::Column::CreatedAt)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(CampaignView::from).collect())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_campaign<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code: &str,
    name: &str,
    description: &str,
    campaign_type: &str,
    multiplier: Decimal,
    bonus_points: i64,
    is_active: bool,
) -> Result<CampaignView, AppError> {
    let created = BaseRepository::<Campaign>::create(
        db,
        campaign::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set(code.to_owned()),
            name: Set(name.to_owned()),
            description: Set(description.to_owned()),
            campaign_type: Set(campaign_type.to_owned()),
            multiplier: Set(multiplier),
            bonus_points: Set(bonus_points),
            is_active: Set(is_active),
            ..Default::default()
        },
    )
    .await?;
    Ok(CampaignView::from(created))
}

#[allow(clippy::too_many_arguments)]
pub async fn update_campaign<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    campaign_id: Uuid,
    name: &str,
    description: &str,
    campaign_type: &str,
    multiplier: Decimal,
    bonus_points: i64,
    is_active: bool,
) -> Result<Option<CampaignView>, AppError> {
    let Some(existing) =
        BaseRepository::<Campaign>::find_by_id_scoped(db, tenant_id, campaign_id).await?
    else {
        return Ok(None);
    };
    let mut active = existing.into_active_model();
    active.name = Set(name.to_owned());
    active.description = Set(description.to_owned());
    active.campaign_type = Set(campaign_type.to_owned());
    active.multiplier = Set(multiplier);
    active.bonus_points = Set(bonus_points);
    active.is_active = Set(is_active);
    let updated = BaseRepository::<Campaign>::update(db, active).await?;
    Ok(Some(CampaignView::from(updated)))
}

pub async fn toggle_campaign<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    campaign_id: Uuid,
) -> Result<Option<CampaignView>, AppError> {
    let Some(existing) =
        BaseRepository::<Campaign>::find_by_id_scoped(db, tenant_id, campaign_id).await?
    else {
        return Ok(None);
    };
    let next_active = !existing.is_active;
    let mut active = existing.into_active_model();
    active.is_active = Set(next_active);
    let updated = BaseRepository::<Campaign>::update(db, active).await?;
    Ok(Some(CampaignView::from(updated)))
}
