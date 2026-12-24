use std::collections::HashMap;

use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::domain::workflow_eval::{evaluate_condition_group, render_template_str};
use crate::domain::workflow_graph::{parse_definition, validate_workflow_dag, WorkflowNode};
use crate::models::entities::workflow_execution;
use crate::repositories::workflow_repository;
use crate::services::workflow_service::dtos::workflow_dto::SimulateWorkflowRequest;
use crate::state::AppState;

fn compute_credit_points(node: &WorkflowNode, ctx: &Value) -> i64 {
    let mode = node.config.get("mode").and_then(Value::as_str).unwrap_or("FIXED");
    if mode == "FORMULA" {
        let amount = ctx.pointer("/order/amount_vnd").and_then(Value::as_i64).unwrap_or(0).max(0);
        let vnd_per_pt = node.config.get("vnd_per_point").and_then(Value::as_i64).unwrap_or(10_000).max(1);
        let mult = node.config.get("multiplier").and_then(Value::as_f64).unwrap_or(1.0);
        let cap = node.config.get("max_points_cap").and_then(Value::as_i64).unwrap_or(5_000);
        let raw = ((amount / vnd_per_pt) as f64 * mult).round() as i64;
        raw.max(0).min(cap.max(0))
    } else {
        node.config.get("points").and_then(Value::as_i64).unwrap_or(0).max(0)
    }
}

pub async fn simulate_portal_workflow(
    state: &AppState,
    tenant_id: Uuid,
    workflow_id: Uuid,
    payload: SimulateWorkflowRequest,
) -> Result<Value, AppError> {
    try_service("workflow_sim_service::simulate_portal_workflow", async {
        let model = workflow_repository::find_workflow_scoped(&state.db, tenant_id, workflow_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.not_found")))?;
        let def_raw = payload.definition_override.unwrap_or(model.draft_definition);
        let def = parse_definition(&def_raw)
            .map_err(|_| AppError::Validation(ts("val.workflow.invalid_definition")))?;
        let issues = validate_workflow_dag(&def);

        let member_ctx = if let Some(mid) = payload.member_id {
            if let Some(snap) = workflow_repository::fetch_member_workflow_snapshot(&state.db, tenant_id, mid).await? {
                serde_json::to_value(&snap).unwrap_or_else(|_| json!({}))
            } else {
                payload.mock_member.unwrap_or_else(|| json!({ "full_name": "Demo Member", "tier": "GOLD", "available_points": 500, "total_spent_vnd": 6000000, "orders_count": 3, "inactive_days": 35, "has_referrer": true }))
            }
        } else {
            payload.mock_member.unwrap_or_else(|| json!({ "full_name": "Demo Member", "tier": "GOLD", "available_points": 500, "total_spent_vnd": 6000000, "orders_count": 3, "inactive_days": 35, "has_referrer": true }))
        };

        let mut ctx = json!({
            "event": payload.mock_event,
            "order": payload.mock_event,
            "member": member_ctx,
            "steps": { "last_points": 0, "last_voucher_code": "RDM-SIM001" }
        });

        let node_map: HashMap<&str, &WorkflowNode> = def.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
        let mut curr_id = def.nodes.iter().find(|n| n.node_type.starts_with("trigger.")).map(|n| n.id.clone());
        let mut visited_nodes = Vec::new();
        let mut taken_edges = Vec::new();
        let mut traces = Vec::new();
        let mut pred_points = 0i64;
        let mut pred_vouchers = Vec::new();
        let mut pred_notis = Vec::new();
        let mut pred_tier: Option<String> = None;

        for _ in 0..32 {
            let Some(nid) = curr_id.take() else { break };
            let Some(node) = node_map.get(nid.as_str()) else { break };
            visited_nodes.push(nid.clone());

            let next_handle = match node.node_type.as_str() {
                "control.if_else" => {
                    let group = node.config.get("condition_group").unwrap_or(&Value::Null);
                    let matched = evaluate_condition_group(group, &ctx, 0);
                    traces.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "result": matched }));
                    if matched { "true".to_string() } else { "false".to_string() }
                }
                "control.switch_tier" => {
                    let tier = ctx.pointer("/member/tier").and_then(Value::as_str).unwrap_or("STANDARD").to_ascii_uppercase();
                    traces.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "branch": tier }));
                    tier
                }
                "action.credit_points" => {
                    let pts = compute_credit_points(node, &ctx);
                    pred_points += pts;
                    ctx["steps"]["last_points"] = json!(pts);
                    traces.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "points_delta": pts }));
                    "next".to_string()
                }
                "action.debit_points" => {
                    let pts = node.config.get("points").and_then(Value::as_i64).unwrap_or(0);
                    pred_points -= pts;
                    traces.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "points_delta": -pts }));
                    "next".to_string()
                }
                "action.issue_voucher" => {
                    let code = "RDM-SIM001".to_string();
                    pred_vouchers.push(code.clone());
                    ctx["steps"]["last_voucher_code"] = json!(code);
                    traces.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "voucher_code": code }));
                    "next".to_string()
                }
                "action.upgrade_tier" => {
                    let t = node.config.get("target_tier").and_then(Value::as_str).unwrap_or("GOLD").to_string();
                    pred_tier = Some(t.clone());
                    traces.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "target_tier": t }));
                    "next".to_string()
                }
                "action.send_notification" => {
                    let tpl = node.config.get("message_template").and_then(Value::as_str).unwrap_or("Workflow notification");
                    let rendered = render_template_str(tpl, &ctx);
                    pred_notis.push(rendered.clone());
                    traces.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "message": rendered }));
                    "next".to_string()
                }
                "control.stop" => {
                    traces.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "STOPPED" }));
                    break;
                }
                _ => {
                    traces.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS" }));
                    "next".to_string()
                }
            };

            if let Some(edge) = def.edges.iter().find(|e| e.source == node.id && (e.source_handle == next_handle || e.source_handle == "next")) {
                taken_edges.push(edge.id.clone());
                curr_id = Some(edge.target.clone());
            }
        }

        Ok(json!({
            "dry_run": true,
            "is_valid": issues.is_empty(),
            "validation_issues": issues,
            "visited_node_ids": visited_nodes,
            "taken_edge_ids": taken_edges,
            "step_traces": traces,
            "predicted_effects": {
                "points_delta": pred_points,
                "vouchers_issued": pred_vouchers,
                "tier_upgraded_to": pred_tier,
                "notifications_preview": pred_notis
            }
        }))
    })
    .await
}

pub async fn list_portal_executions(
    state: &AppState,
    tenant_id: Uuid,
    workflow_id: Option<Uuid>,
    status: Option<&str>,
    limit: u64,
) -> Result<Vec<workflow_execution::Model>, AppError> {
    try_service("workflow_sim_service::list_portal_executions", async {
        workflow_repository::list_executions(&state.db, tenant_id, workflow_id, status, limit).await
    })
    .await
}

pub async fn get_portal_execution(
    state: &AppState,
    tenant_id: Uuid,
    exec_id: Uuid,
) -> Result<workflow_execution::Model, AppError> {
    try_service("workflow_sim_service::get_portal_execution", async {
        workflow_repository::find_execution_scoped(&state.db, tenant_id, exec_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("svc.workflow.exec_not_found")))
    })
    .await
}
