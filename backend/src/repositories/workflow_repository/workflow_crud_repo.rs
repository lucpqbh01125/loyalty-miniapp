use chrono::Utc;
use sea_orm::{
    ColumnTrait, ConnectionTrait, IntoActiveModel, PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use serde_json::Value;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{Workflow, WorkflowVersion};
use crate::models::entities::{workflow, workflow_version};
use crate::repositories::base_repository::BaseRepository;

pub async fn list_workflows<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<Vec<workflow::Model>, AppError> {
    Ok(BaseRepository::<Workflow>::query_for_tenant(tenant_id)
        .order_by_asc(workflow::Column::ExecutionPriority)
        .order_by_desc(workflow::Column::UpdatedAt)
        .all(db)
        .await?)
}

pub async fn find_workflow_scoped<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    workflow_id: Uuid,
) -> Result<Option<workflow::Model>, AppError> {
    BaseRepository::<Workflow>::find_by_id_scoped(db, tenant_id, workflow_id).await
}

pub async fn find_workflow_by_id_unscoped<C: ConnectionTrait>(
    db: &C,
    workflow_id: Uuid,
) -> Result<Option<workflow::Model>, AppError> {
    BaseRepository::<Workflow>::find_by_id(db, workflow_id).await
}

pub async fn count_tenant_active_workflows<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<u64, AppError> {
    Ok(BaseRepository::<Workflow>::query_for_tenant(tenant_id)
        .filter(workflow::Column::Status.eq("ACTIVE"))
        .count(db)
        .await?)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_workflow<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code: &str,
    name: &str,
    description: &str,
    trigger_type: &str,
    execution_priority: i32,
    stacking_mode: &str,
    exclusivity_group: Option<String>,
    re_entry_policy: &str,
    cooldown_days: i32,
    draft_definition: Value,
) -> Result<workflow::Model, AppError> {
    let now = Utc::now();
    BaseRepository::<Workflow>::create(
        db,
        workflow::ActiveModel {
            id: Set(Uuid::new_v4()),
            tenant_id: Set(tenant_id),
            code: Set(code.to_owned()),
            name: Set(name.to_owned()),
            description: Set(description.to_owned()),
            trigger_type: Set(trigger_type.to_owned()),
            status: Set("DRAFT".to_owned()),
            execution_priority: Set(execution_priority.clamp(1, 100)),
            stacking_mode: Set(stacking_mode.to_owned()),
            exclusivity_group: Set(exclusivity_group),
            re_entry_policy: Set(re_entry_policy.to_owned()),
            cooldown_days: Set(cooldown_days.max(0)),
            current_version: Set(0),
            draft_definition: Set(draft_definition),
            published_definition: Set(None),
            total_runs: Set(0),
            success_runs: Set(0),
            failed_runs: Set(0),
            last_run_at: Set(None),
            created_at: Set(now),
            updated_at: Set(now),
        },
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn save_draft_definition<C: ConnectionTrait>(
    db: &C,
    model: workflow::Model,
    name: &str,
    description: &str,
    trigger_type: &str,
    execution_priority: i32,
    stacking_mode: &str,
    exclusivity_group: Option<String>,
    re_entry_policy: &str,
    cooldown_days: i32,
    draft_definition: Value,
) -> Result<workflow::Model, AppError> {
    let mut active = model.into_active_model();
    active.name = Set(name.to_owned());
    active.description = Set(description.to_owned());
    active.trigger_type = Set(trigger_type.to_owned());
    active.execution_priority = Set(execution_priority.clamp(1, 100));
    active.stacking_mode = Set(stacking_mode.to_owned());
    active.exclusivity_group = Set(exclusivity_group);
    active.re_entry_policy = Set(re_entry_policy.to_owned());
    active.cooldown_days = Set(cooldown_days.max(0));
    active.draft_definition = Set(draft_definition);
    active.updated_at = Set(Utc::now());
    BaseRepository::<Workflow>::update(db, active).await
}

pub async fn publish_workflow_tx<C: ConnectionTrait>(
    db: &C,
    model: workflow::Model,
    trigger_type: &str,
    definition_json: Value,
) -> Result<(workflow::Model, i32), AppError> {
    let next_ver = model.current_version + 1;
    let now = Utc::now();
    let tenant_id = model.tenant_id;
    let workflow_id = model.id;

    BaseRepository::<WorkflowVersion>::create(
        db,
        workflow_version::ActiveModel {
            id: Set(Uuid::new_v4()),
            tenant_id: Set(tenant_id),
            workflow_id: Set(workflow_id),
            version_number: Set(next_ver),
            trigger_type: Set(trigger_type.to_owned()),
            definition_json: Set(definition_json.clone()),
            published_at: Set(now),
        },
    )
    .await?;

    let mut active = model.into_active_model();
    active.trigger_type = Set(trigger_type.to_owned());
    active.current_version = Set(next_ver);
    active.published_definition = Set(Some(definition_json));
    active.status = Set("ACTIVE".to_owned());
    active.updated_at = Set(now);
    let updated = BaseRepository::<Workflow>::update(db, active).await?;
    Ok((updated, next_ver))
}

pub async fn set_workflow_status<C: ConnectionTrait>(
    db: &C,
    model: workflow::Model,
    status: &str,
) -> Result<workflow::Model, AppError> {
    let mut active = model.into_active_model();
    active.status = Set(status.to_owned());
    active.updated_at = Set(Utc::now());
    BaseRepository::<Workflow>::update(db, active).await
}

pub async fn list_versions<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    workflow_id: Uuid,
) -> Result<Vec<workflow_version::Model>, AppError> {
    Ok(BaseRepository::<WorkflowVersion>::query_for_tenant(tenant_id)
        .filter(workflow_version::Column::WorkflowId.eq(workflow_id))
        .order_by_desc(workflow_version::Column::VersionNumber)
        .all(db)
        .await?)
}

pub async fn find_version<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    workflow_id: Uuid,
    version_number: i32,
) -> Result<Option<workflow_version::Model>, AppError> {
    Ok(BaseRepository::<WorkflowVersion>::query_for_tenant(tenant_id)
        .filter(workflow_version::Column::WorkflowId.eq(workflow_id))
        .filter(workflow_version::Column::VersionNumber.eq(version_number))
        .one(db)
        .await?)
}

pub async fn rollback_to_version_tx<C: ConnectionTrait>(
    db: &C,
    model: workflow::Model,
    ver: &workflow_version::Model,
) -> Result<workflow::Model, AppError> {
    let mut active = model.into_active_model();
    active.trigger_type = Set(ver.trigger_type.clone());
    active.current_version = Set(ver.version_number);
    active.draft_definition = Set(ver.definition_json.clone());
    active.published_definition = Set(Some(ver.definition_json.clone()));
    active.updated_at = Set(Utc::now());
    BaseRepository::<Workflow>::update(db, active).await
}
