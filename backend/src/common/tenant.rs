use sea_orm::ConnectionTrait;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::repositories::store_repository;

pub async fn resolve_store_id<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    requested: Option<Uuid>,
    claims_store: Option<Uuid>,
) -> Result<Uuid, AppError> {
    if let Some(sid) = requested.or(claims_store) {
        if let Some(id) = store_repository::find_store_in_tenant(db, sid, tenant_id).await? {
            return Ok(id);
        }
    }
    store_repository::find_first_active_store_id(db, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound(ts("no_store_in_tenant")))
}
