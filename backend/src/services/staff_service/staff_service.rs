use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::models::staff_user::StaffUserView;
use crate::repositories::staff_user_repository;
use crate::services::staff_service::dtos::staff_dto::UpsertStaffRequest;
use crate::state::AppState;

pub async fn list_portal_staff(
    state: &AppState,
    tenant_id: Uuid,
) -> Result<Vec<StaffUserView>, AppError> {
    try_service("staff_service::list_portal_staff", async {
        staff_user_repository::list_staff(&state.db, tenant_id).await
    })
    .await
}

pub async fn create_portal_staff(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    payload: UpsertStaffRequest,
) -> Result<StaffUserView, AppError> {
    try_service("staff_service::create_portal_staff", async {
        if payload.username.len() < 3 {
            return Err(AppError::Validation(ts("svc.staff.create_fields_required")));
        }

        let tx = state.db.begin().await?;
        let created_id = staff_user_repository::insert_staff(
            &tx,
            tenant_id,
            payload.store_id,
            &payload.username,
            &payload.full_name,
            &payload.role,
            payload.is_active.unwrap_or(true),
        )
        .await?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "STAFF_CREATED",
            "STAFF_USER",
            &payload.username,
            &t_args("svc.staff.audit_created", &[&payload.full_name, &payload.role]),
            None,
            Some(json!({ "username": payload.username, "role": payload.role, "store_id": payload.store_id })),
        )
        .await?;

        tx.commit().await?;

        staff_user_repository::find_staff_view_by_id(&state.db, created_id).await
    })
    .await
}

pub async fn update_portal_staff(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    staff_id: Uuid,
    payload: UpsertStaffRequest,
) -> Result<StaffUserView, AppError> {
    try_service("staff_service::update_portal_staff", async {
        let tx = state.db.begin().await?;
        let (uid, uname) = staff_user_repository::update_staff(
            &tx,
            tenant_id,
            staff_id,
            &payload.full_name,
            &payload.role,
            payload.store_id,
            payload.is_active,
        )
        .await?
        .ok_or_else(|| AppError::NotFound(ts("svc.staff.not_found")))?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "STAFF_UPDATED",
            "STAFF_USER",
            &uname,
            &t_args("svc.staff.audit_updated", &[&payload.full_name, &payload.role]),
            None,
            Some(json!({ "full_name": payload.full_name, "role": payload.role, "store_id": payload.store_id })),
        )
        .await?;

        tx.commit().await?;

        staff_user_repository::find_staff_view_by_id(&state.db, uid).await
    })
    .await
}

pub async fn toggle_portal_staff(
    state: &AppState,
    tenant_id: Uuid,
    staff_id: Uuid,
) -> Result<(StaffUserView, bool), AppError> {
    try_service("staff_service::toggle_portal_staff", async {
        let (uid, _uname, active) =
            staff_user_repository::toggle_staff(&state.db, tenant_id, staff_id)
                .await?
                .ok_or_else(|| AppError::NotFound(ts("svc.staff.not_found")))?;

        let row = staff_user_repository::find_staff_view_by_id(&state.db, uid).await?;
        Ok((row, active))
    })
    .await
}
