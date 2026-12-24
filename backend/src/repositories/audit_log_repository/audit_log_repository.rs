use sea_orm::{ColumnTrait, ConnectionTrait, QueryFilter, QueryOrder, QuerySelect, Set};
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::audit_log::AuditLogView;
use crate::models::entities::audit_log;
use crate::models::entities::prelude::AuditLog;
use crate::repositories::base_repository::BaseRepository;

#[allow(clippy::too_many_arguments)]
pub async fn insert_audit_log<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    action: &str,
    entity_type: &str,
    entity_id: &str,
    reason: &str,
    before_json: Option<Value>,
    after_json: Option<Value>,
) -> Result<(), AppError> {
    BaseRepository::<AuditLog>::create(
        db,
        audit_log::ActiveModel {
            tenant_id: Set(tenant_id),
            actor_role: Set(actor_role.to_owned()),
            actor_id: Set(actor_id.to_owned()),
            action: Set(action.to_owned()),
            entity_type: Set(entity_type.to_owned()),
            entity_id: Set(entity_id.to_owned()),
            reason: Set(reason.to_owned()),
            before_json: Set(before_json),
            after_json: Set(after_json),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

pub async fn list_audit_logs<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    action: Option<&str>,
    actor_role: Option<&str>,
) -> Result<Vec<AuditLogView>, AppError> {
    let mut query = BaseRepository::<AuditLog>::query_for_tenant(tenant_id);
    if let Some(act) = action {
        query = query.filter(audit_log::Column::Action.eq(act));
    }
    if let Some(role) = actor_role {
        query = query.filter(audit_log::Column::ActorRole.eq(role));
    }
    let rows = query
        .order_by_desc(audit_log::Column::CreatedAt)
        .order_by_desc(audit_log::Column::Id)
        .limit(100)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(AuditLogView::from).collect())
}
