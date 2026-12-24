use std::collections::HashSet;

use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::auth::sha256_hex;
use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::constants::plans::PLAN_BASIC;
use crate::domain::workflow_graph::parse_definition;
use crate::repositories::{tenant_repository, workflow_repository};
use crate::services::workflow_service::dtos::workflow_dto::{
    KillSwitchWorkflowRequest, OpenCustomEventRequest, TriggerCohortRequest,
};
use crate::services::workflow_service::workflow_action_exec::walk_workflow_dag_live;
use crate::state::AppState;

pub async fn dispatch_workflow_event(
    state: &AppState,
    tenant_id: Uuid,
    trigger_type: &str,
    trigger_event_id: &str,
    member_id: Option<Uuid>,
    event_payload: Value,
) -> Result<usize, AppError> {
    try_service("workflow_runner_service::dispatch_workflow_event", async {
        let active_list =
            workflow_repository::list_active_workflows_for_trigger(&state.db, tenant_id, trigger_type)
                .await?;
        if active_list.is_empty() {
            return Ok(0);
        }

        let member_snap = match member_id {
            Some(mid) => {
                workflow_repository::fetch_member_workflow_snapshot(&state.db, tenant_id, mid).await?
            }
            None => None,
        };
        let member_code = member_snap.as_ref().map(|m| m.member_code.clone());
        let member_json = member_snap
            .as_ref()
            .and_then(|m| serde_json::to_value(m).ok())
            .unwrap_or_else(|| json!({}));

        let mut claimed_groups: HashSet<String> = HashSet::new();
        let mut executed = 0usize;

        for wf in active_list {
            if workflow_repository::execution_exists_for_event(&state.db, tenant_id, wf.id, trigger_event_id).await? {
                continue;
            }
            if wf.stacking_mode == "EXCLUSIVE_GROUP" {
                if let Some(ref grp) = wf.exclusivity_group {
                    if !claimed_groups.insert(grp.clone()) {
                        let _ = workflow_repository::insert_execution(
                            &state.db, tenant_id, &wf, member_id, member_code.clone(),
                            trigger_type, trigger_event_id, "SKIPPED_EXCLUSIVITY", json!({}),
                        ).await;
                        continue;
                    }
                }
            }
            if let Some(mid) = member_id {
                if workflow_repository::is_blocked_by_reentry(&state.db, tenant_id, wf.id, mid, &wf.re_entry_policy, wf.cooldown_days).await? {
                    let _ = workflow_repository::insert_execution(
                        &state.db, tenant_id, &wf, member_id, member_code.clone(),
                        trigger_type, trigger_event_id, "SKIPPED_COOLDOWN", json!({}),
                    ).await;
                    continue;
                }
            }

            let def_val = wf.published_definition.clone().unwrap_or_else(|| wf.draft_definition.clone());
            let Ok(def) = parse_definition(&def_val) else { continue };
            let ctx = json!({
                "event": event_payload,
                "order": event_payload,
                "member": member_json,
                "steps": { "last_points": 0, "last_voucher_code": "" }
            });
            let exec = workflow_repository::insert_execution(
                &state.db, tenant_id, &wf, member_id, member_code.clone(),
                trigger_type, trigger_event_id, "RUNNING", ctx,
            )
            .await?;
            if let Err(err) = walk_workflow_dag_live(&state.db, &state.realtime, exec.clone(), &def, None, false).await {
                let _ = workflow_repository::update_execution(
                    &state.db, exec, "FAILED", None, None, 0, 0, 0, json!({}), json!([]), &err.to_string(),
                ).await;
                let _ = workflow_repository::bump_workflow_stats(&state.db, tenant_id, wf.id, false).await;
            } else {
                executed += 1;
            }
        }
        Ok(executed)
    })
    .await
}

pub async fn retry_portal_execution(
    state: &AppState,
    tenant_id: Uuid,
    exec_id: Uuid,
) -> Result<Value, AppError> {
    try_service("workflow_runner_service::retry_portal_execution", async {
        let exec = workflow_repository::find_execution_scoped(&state.db, tenant_id, exec_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.exec_not_found")))?;
        let wf = workflow_repository::find_workflow_scoped(&state.db, tenant_id, exec.workflow_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.not_found")))?;
        let def_val = wf.published_definition.unwrap_or(wf.draft_definition);
        let def = parse_definition(&def_val)
            .map_err(|_| AppError::Validation(ts("val.workflow.invalid_definition")))?;
        let start = exec.current_node_id.clone();
        let updated = walk_workflow_dag_live(&state.db, &state.realtime, exec, &def, start, true).await?;
        Ok(serde_json::to_value(updated).unwrap_or_else(|_| json!({})))
    })
    .await
}

pub async fn trigger_portal_cohort(
    state: &AppState,
    tenant_id: Uuid,
    workflow_id: Uuid,
    payload: TriggerCohortRequest,
) -> Result<Value, AppError> {
    try_service("workflow_runner_service::trigger_portal_cohort", async {
        let wf = workflow_repository::find_workflow_scoped(&state.db, tenant_id, workflow_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.not_found")))?;
        let limit = payload.limit.unwrap_or(20).clamp(1, 50);
        let member_ids = workflow_repository::list_active_member_ids_for_tenant(&state.db, tenant_id, limit).await?;
        let batch_tag = Uuid::new_v4().to_string();
        let mut count = 0usize;
        for mid in member_ids {
            let ev_id = format!("cohort:{}:{}:{}", wf.code, &batch_tag[..8], mid);
            count += dispatch_workflow_event(
                state,
                tenant_id,
                &wf.trigger_type,
                &ev_id,
                Some(mid),
                json!({ "cohort_batch": batch_tag, "trigger_type": wf.trigger_type }),
            )
            .await
            .unwrap_or(0);
        }
        Ok(json!({ "triggered_count": count }))
    })
    .await
}

pub async fn ingest_open_workflow_event(
    state: &AppState,
    api_key: &str,
    idem_header: Option<&str>,
    payload: OpenCustomEventRequest,
) -> Result<Value, AppError> {
    try_service("workflow_runner_service::ingest_open_workflow_event", async {
        let key_hash = sha256_hex(api_key.trim());
        let tenant = tenant_repository::find_active_tenant_by_api_key_hash(&state.db, &key_hash)
            .await?
            .ok_or_else(|| AppError::Unauthorized(ts("invalid_api_key")))?;
        if tenant.saas_plan == PLAN_BASIC || !tenant.open_api_enabled {
            return Err(AppError::Forbidden(ts("platform_open_api_disabled")));
        }
        let ev_id = idem_header
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .or(payload.event_id)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let ran = dispatch_workflow_event(
            state,
            tenant.id,
            &payload.event_type,
            &ev_id,
            payload.member_id,
            payload.payload.unwrap_or_else(|| json!({})),
        )
        .await?;
        Ok(json!({ "event_id": ev_id, "workflows_executed": ran }))
    })
    .await
}

pub async fn get_platform_workflows_health(state: &AppState) -> Result<Value, AppError> {
    try_service("workflow_runner_service::get_platform_workflows_health", async {
        let items = workflow_repository::fetch_platform_workflows_overview(&state.db, 100).await?;
        let active_count = items.iter().filter(|w| w.status == "ACTIVE").count();
        let killed_count = items.iter().filter(|w| w.status == "KILLED").count();
        let total_runs: i64 = items.iter().map(|w| w.total_runs).sum();
        let failed_runs: i64 = items.iter().map(|w| w.failed_runs).sum();
        Ok(json!({
            "summary": {
                "total_workflows": items.len(),
                "active_workflows": active_count,
                "killed_workflows": killed_count,
                "total_runs": total_runs,
                "failed_runs": failed_runs
            },
            "workflows": items
        }))
    })
    .await
}

pub async fn kill_switch_platform_workflow(
    state: &AppState,
    workflow_id: Uuid,
    _payload: KillSwitchWorkflowRequest,
) -> Result<Value, AppError> {
    try_service("workflow_runner_service::kill_switch_platform_workflow", async {
        let wf = workflow_repository::find_workflow_by_id_unscoped(&state.db, workflow_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.not_found")))?;
        let updated = workflow_repository::set_workflow_status(&state.db, wf, "KILLED").await?;
        Ok(serde_json::to_value(updated).unwrap_or_else(|_| json!({})))
    })
    .await
}
