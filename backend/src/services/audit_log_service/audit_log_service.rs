use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::try_catch::try_service;
use crate::models::audit_log::AuditLogView;
use crate::repositories::audit_log_repository;
use crate::services::audit_log_service::dtos::audit_log_dto::AuditLogQuery;
use crate::state::AppState;

pub async fn get_portal_audit_logs(
    state: &AppState,
    tenant_id: Uuid,
    query: AuditLogQuery,
) -> Result<Vec<AuditLogView>, AppError> {
    try_service("audit_log_service::get_portal_audit_logs", async {
        audit_log_repository::list_audit_logs(
            &state.db,
            tenant_id,
            query.action.as_deref().filter(|s| !s.is_empty()),
            query.actor_role.as_deref().filter(|s| !s.is_empty()),
        )
        .await
    })
    .await
}
