use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::constants::plans::{PLAN_BASIC, PLAN_BUSINESS};
use crate::domain::workflow_graph::{extract_trigger_type, parse_definition, validate_workflow_dag};
use crate::domain::workflow_templates::{
    all_workflow_templates, find_template_by_code, WorkflowTemplateSpec,
};
use crate::models::entities::workflow;
use crate::models::workflow::{WorkflowDetailView, WorkflowVersionView};
use crate::repositories::{tenant_repository, workflow_repository};
use crate::services::workflow_service::dtos::workflow_dto::{
    CreateWorkflowRequest, SaveWorkflowDraftRequest,
};
use crate::state::AppState;

fn plan_workflow_limit(saas_plan: &str) -> u64 {
    match saas_plan {
        PLAN_BASIC => 3,
        PLAN_BUSINESS => 15,
        _ => 100,
    }
}

fn default_blank_definition(trigger_type: &str) -> Value {
    json!({
        "schema_version": "1.0",
        "settings": { "timezone": "Asia/Ho_Chi_Minh", "max_points_cap_per_execution": 5000 },
        "nodes": [{
            "id": "n_trg",
            "type": trigger_type,
            "label": "Trigger",
            "position": { "x": 260, "y": 40 },
            "config": {}
        }],
        "edges": []
    })
}

fn to_detail_view(m: workflow::Model, versions: Vec<WorkflowVersionView>) -> WorkflowDetailView {
    WorkflowDetailView {
        id: m.id, tenant_id: m.tenant_id, code: m.code, name: m.name, description: m.description,
        trigger_type: m.trigger_type, status: m.status, execution_priority: m.execution_priority,
        stacking_mode: m.stacking_mode, exclusivity_group: m.exclusivity_group,
        re_entry_policy: m.re_entry_policy, cooldown_days: m.cooldown_days,
        current_version: m.current_version, draft_definition: m.draft_definition,
        published_definition: m.published_definition, total_runs: m.total_runs,
        success_runs: m.success_runs, failed_runs: m.failed_runs, last_run_at: m.last_run_at,
        created_at: m.created_at, updated_at: m.updated_at, versions,
    }
}

pub async fn list_templates() -> Result<Vec<WorkflowTemplateSpec>, AppError> {
    try_service("workflow_manage_service::list_templates", async { Ok(all_workflow_templates()) }).await
}

pub async fn list_portal_workflows(state: &AppState, tenant_id: Uuid) -> Result<Vec<workflow::Model>, AppError> {
    try_service("workflow_manage_service::list_portal_workflows", async {
        workflow_repository::list_workflows(&state.db, tenant_id).await
    }).await
}

pub async fn get_portal_workflow(state: &AppState, tenant_id: Uuid, workflow_id: Uuid) -> Result<WorkflowDetailView, AppError> {
    try_service("workflow_manage_service::get_portal_workflow", async {
        let model = workflow_repository::find_workflow_scoped(&state.db, tenant_id, workflow_id)
            .await?.ok_or_else(|| AppError::NotFound(ts("svc.workflow.not_found")))?;
        let versions = workflow_repository::list_versions(&state.db, tenant_id, workflow_id).await?
            .into_iter().map(|v| WorkflowVersionView { id: v.id, version_number: v.version_number, trigger_type: v.trigger_type, published_at: v.published_at }).collect();
        Ok(to_detail_view(model, versions))
    }).await
}

pub async fn create_portal_workflow(
    state: &AppState,
    tenant_id: Uuid,
    payload: CreateWorkflowRequest,
) -> Result<workflow::Model, AppError> {
    try_service("workflow_manage_service::create_portal_workflow", async {
        let tpl = payload.template_code.as_deref().and_then(find_template_by_code);
        let raw_code = payload
            .code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_ascii_uppercase())
            .unwrap_or_else(|| format!("WF_{}", Uuid::new_v4().to_string().replace('-', "")[..8].to_ascii_uppercase()));
        let trigger_type = payload
            .trigger_type
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| tpl.as_ref().map(|t| t.trigger_type.to_string()))
            .unwrap_or_else(|| "trigger.order_completed".to_string());
        let def_json = payload
            .definition
            .or_else(|| tpl.as_ref().map(|t| t.definition.clone()))
            .unwrap_or_else(|| default_blank_definition(&trigger_type));
        let priority = payload.execution_priority.or_else(|| tpl.as_ref().map(|t| t.execution_priority)).unwrap_or(50);
        let stacking = payload.stacking_mode.unwrap_or_else(|| tpl.as_ref().map(|t| t.stacking_mode).unwrap_or("STACKABLE").to_string());
        let excl = payload.exclusivity_group.or_else(|| tpl.as_ref().and_then(|t| t.exclusivity_group.map(ToOwned::to_owned)));
        let reentry = payload.re_entry_policy.unwrap_or_else(|| tpl.as_ref().map(|t| t.re_entry_policy).unwrap_or("ALLOW_ALWAYS").to_string());
        let cooldown = payload.cooldown_days.or_else(|| tpl.as_ref().map(|t| t.cooldown_days)).unwrap_or(0);

        workflow_repository::insert_workflow(
            &state.db, tenant_id, &raw_code, &payload.name,
            &payload.description.unwrap_or_default(), &trigger_type,
            priority, &stacking, excl, &reentry, cooldown, def_json,
        )
        .await
    })
    .await
}

pub async fn save_portal_draft(
    state: &AppState,
    tenant_id: Uuid,
    workflow_id: Uuid,
    payload: SaveWorkflowDraftRequest,
) -> Result<workflow::Model, AppError> {
    try_service("workflow_manage_service::save_portal_draft", async {
        let model = workflow_repository::find_workflow_scoped(&state.db, tenant_id, workflow_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.not_found")))?;
        let parsed = parse_definition(&payload.definition)
            .map_err(|_| AppError::Validation(ts("val.workflow.invalid_definition")))?;
        let trigger_type = extract_trigger_type(&parsed).unwrap_or_else(|| model.trigger_type.clone());
        let prio = payload.execution_priority.unwrap_or(model.execution_priority);
        let stack = payload.stacking_mode.unwrap_or_else(|| model.stacking_mode.clone());
        let excl = payload.exclusivity_group.or_else(|| model.exclusivity_group.clone());
        let reentry = payload.re_entry_policy.unwrap_or_else(|| model.re_entry_policy.clone());
        let cooldown = payload.cooldown_days.unwrap_or(model.cooldown_days);
        let desc = payload.description.unwrap_or_else(|| model.description.clone());
        workflow_repository::save_draft_definition(
            &state.db, model, &payload.name, &desc, &trigger_type,
            prio, &stack, excl, &reentry, cooldown, payload.definition,
        )
        .await
    })
    .await
}

pub async fn validate_portal_draft(
    state: &AppState,
    tenant_id: Uuid,
    workflow_id: Uuid,
    definition_override: Option<Value>,
) -> Result<Value, AppError> {
    try_service("workflow_manage_service::validate_portal_draft", async {
        let model = workflow_repository::find_workflow_scoped(&state.db, tenant_id, workflow_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.not_found")))?;
        let target = definition_override.unwrap_or(model.draft_definition);
        let parsed = parse_definition(&target)
            .map_err(|_| AppError::Validation(ts("val.workflow.invalid_definition")))?;
        let issues = validate_workflow_dag(&parsed);
        Ok(json!({ "is_valid": issues.is_empty(), "issues": issues }))
    })
    .await
}

pub async fn publish_portal_workflow(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    workflow_id: Uuid,
) -> Result<(workflow::Model, i32), AppError> {
    try_service("workflow_manage_service::publish_portal_workflow", async {
        let model = workflow_repository::find_workflow_scoped(&state.db, tenant_id, workflow_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.not_found")))?;
        if model.status == "KILLED" {
            return Err(AppError::Forbidden(ts("svc.workflow.killed_by_platform")));
        }
        let parsed = parse_definition(&model.draft_definition)
            .map_err(|_| AppError::Validation(ts("val.workflow.invalid_definition")))?;
        let issues = validate_workflow_dag(&parsed);
        if !issues.is_empty() {
            return Err(AppError::Validation(t_args("svc.workflow.validation_failed", &[&issues.len().to_string()])));
        }
        if model.status != "ACTIVE" {
            let plan = tenant_repository::fetch_tenant_plan(&state.db, tenant_id)
                .await
                .unwrap_or_else(|_| PLAN_BUSINESS.to_string());
            let limit = plan_workflow_limit(&plan);
            let active_now = workflow_repository::count_tenant_active_workflows(&state.db, tenant_id).await?;
            if active_now >= limit {
                return Err(AppError::Forbidden(t_args("svc.workflow.quota_exceeded", &[&limit.to_string()])));
            }
        }
        let trigger_type = extract_trigger_type(&parsed).unwrap_or_else(|| model.trigger_type.clone());
        let def_clone = model.draft_definition.clone();
        let code = model.code.clone();
        let tx = state.db.begin().await?;
        let (updated, ver) = workflow_repository::publish_workflow_tx(&tx, model, &trigger_type, def_clone).await?;
        write_audit_log(&tx, tenant_id, actor_role, actor_id, "WORKFLOW_PUBLISHED", "WORKFLOW", &code, &format!("v{ver}"), None, Some(json!({ "version": ver }))).await?;
        tx.commit().await?;
        Ok((updated, ver))
    })
    .await
}

pub async fn set_portal_workflow_status(
    state: &AppState,
    tenant_id: Uuid,
    workflow_id: Uuid,
    status: &str,
) -> Result<workflow::Model, AppError> {
    try_service("workflow_manage_service::set_portal_workflow_status", async {
        let model = workflow_repository::find_workflow_scoped(&state.db, tenant_id, workflow_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.not_found")))?;
        if model.status == "KILLED" {
            return Err(AppError::Forbidden(ts("svc.workflow.killed_by_platform")));
        }
        workflow_repository::set_workflow_status(&state.db, model, status).await
    })
    .await
}

pub async fn rollback_portal_workflow(
    state: &AppState,
    tenant_id: Uuid,
    workflow_id: Uuid,
    version_number: i32,
) -> Result<workflow::Model, AppError> {
    try_service("workflow_manage_service::rollback_portal_workflow", async {
        let model = workflow_repository::find_workflow_scoped(&state.db, tenant_id, workflow_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.not_found")))?;
        let ver = workflow_repository::find_version(&state.db, tenant_id, workflow_id, version_number)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.version_not_found")))?;
        let tx = state.db.begin().await?;
        let updated = workflow_repository::rollback_to_version_tx(&tx, model, &ver).await?;
        tx.commit().await?;
        Ok(updated)
    })
    .await
}
