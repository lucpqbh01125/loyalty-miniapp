use sea_orm::ConnectionTrait;
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::repositories::audit_log_repository;

#[allow(clippy::too_many_arguments)]
pub async fn write_audit_log<C>(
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
) -> Result<(), AppError>
where
    C: ConnectionTrait,
{
    audit_log_repository::insert_audit_log(
        db,
        tenant_id,
        actor_role,
        actor_id,
        action,
        entity_type,
        entity_id,
        reason,
        before_json,
        after_json,
    )
    .await
}
