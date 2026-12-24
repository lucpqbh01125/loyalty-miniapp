use std::collections::HashMap;
use std::time::Instant;

use chrono::{Duration, Timelike, Utc};
use sea_orm::{DatabaseConnection, TransactionTrait};
use serde_json::{json, Value};

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::t_args;
use crate::common::realtime::RealtimeHub;
use crate::common::try_catch::try_service;
use crate::constants::events::{POINTS_EARNED, WORKFLOW_EXECUTED};
use crate::domain::ledger::compute_refund_compensation;
use crate::domain::redemption::{generate_one_time_code, STATUS_RESERVED};
use crate::domain::workflow_eval::{evaluate_condition_group, render_template_str};
use crate::domain::workflow_graph::{parse_definition, WorkflowDefinition, WorkflowNode};
use crate::models::entities::workflow_execution;
use crate::repositories::{
    point_ledger_repository, redemption_repository, reward_repository, workflow_repository,
};
use crate::services::loyalty_service::append_ledger_and_update_member;
use crate::services::loyalty_service::dtos::ledger_dto::LedgerAppendInput;

fn compute_points(node: &WorkflowNode, ctx: &Value) -> i64 {
    let mode = node.config.get("mode").and_then(Value::as_str).unwrap_or("FIXED");
    if mode == "FORMULA" {
        let amount = ctx.pointer("/order/amount_vnd").and_then(Value::as_i64).unwrap_or(0).max(0);
        let vnd_per_pt = node.config.get("vnd_per_point").and_then(Value::as_i64).unwrap_or(10_000).max(1);
        let mult = node.config.get("multiplier").and_then(Value::as_f64).unwrap_or(1.0);
        let cap = node.config.get("max_points_cap").and_then(Value::as_i64).unwrap_or(5_000);
        (((amount / vnd_per_pt) as f64 * mult).round() as i64).max(0).min(cap.max(0))
    } else {
        node.config.get("points").and_then(Value::as_i64).unwrap_or(0).max(0)
    }
}

pub(crate) async fn walk_workflow_dag_live(
    db: &DatabaseConnection,
    realtime: &RealtimeHub,
    exec: workflow_execution::Model,
    def: &WorkflowDefinition,
    start_node_id: Option<String>,
    skip_first_delay: bool,
) -> Result<workflow_execution::Model, AppError> {
    let node_map: HashMap<&str, &WorkflowNode> = def.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut curr_id = start_node_id.or_else(|| def.nodes.iter().find(|n| n.node_type.starts_with("trigger.")).map(|n| n.id.clone()));
    let mut ctx = exec.context_json.clone();
    let mut logs: Vec<Value> = exec.step_logs_json.as_array().cloned().unwrap_or_default();
    let mut total_pts = exec.points_delta;
    let mut total_vch = exec.vouchers_issued;
    let mut total_noti = exec.notifications_sent;
    let mut first_step = true;

    for _ in 0..32 {
        let Some(nid) = curr_id.take() else { break };
        let Some(node) = node_map.get(nid.as_str()) else { break };
        let t0 = Instant::now();
        let is_first = first_step;
        first_step = false;

        let next_handle = match node.node_type.as_str() {
            "control.if_else" => {
                let matched = evaluate_condition_group(node.config.get("condition_group").unwrap_or(&Value::Null), &ctx, 0);
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "result": matched, "duration_ms": t0.elapsed().as_millis() as i64 }));
                if matched { "true".to_string() } else { "false".to_string() }
            }
            "control.switch_tier" => {
                let tier = ctx.pointer("/member/tier").and_then(Value::as_str).unwrap_or("STANDARD").to_ascii_uppercase();
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "branch": tier, "duration_ms": t0.elapsed().as_millis() as i64 }));
                tier
            }
            "delay.duration" | "delay.wait_until" => {
                let secs = node.config.get("duration_seconds").and_then(Value::as_i64).unwrap_or(60).max(1);
                if !(is_first && skip_first_delay) {
                    let wake_at = Utc::now() + Duration::seconds(secs);
                    logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "WAITING", "wake_at": wake_at, "duration_ms": t0.elapsed().as_millis() as i64 }));
                    return workflow_repository::update_execution(db, exec, "WAITING", Some(node.id.clone()), Some(wake_at), total_pts, total_vch, total_noti, ctx, Value::Array(logs), "").await;
                }
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "resumed": true, "duration_ms": t0.elapsed().as_millis() as i64 }));
                "next".to_string()
            }
            "delay.quiet_hours_guard" => {
                let vn_hour = ((Utc::now().hour() + 7) % 24) as i64;
                let from_h = node.config.get("allowed_from").and_then(Value::as_i64).unwrap_or(8);
                let to_h = node.config.get("allowed_to").and_then(Value::as_i64).unwrap_or(21);
                let ok = vn_hour >= from_h && vn_hour < to_h;
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "vn_hour": vn_hour, "within_window": ok, "duration_ms": t0.elapsed().as_millis() as i64 }));
                "next".to_string()
            }
            "action.credit_points" | "action.restore_points" => {
                let pts = compute_points(node, &ctx);
                if let (Some(mid), true) = (exec.member_id, pts > 0) {
                    let tx = db.begin().await?;
                    let idem = format!("wf:{}:{}", exec.id, node.id);
                    let reason = t_args("svc.workflow.ledger_credit_reason", &[&exec.workflow_name]);
                    let exp = node.config.get("expiry_days").and_then(Value::as_i64).map(|d| Utc::now() + Duration::days(d.max(1)));
                    let res = append_ledger_and_update_member(&tx, LedgerAppendInput {
                        tenant_id: exec.tenant_id, member_id: mid, entry_type: "WORKFLOW_CREDIT",
                        points_delta: pts, locked_delta: 0, lifetime_delta: pts, spent_delta_vnd: 0,
                        ref_type: "WORKFLOW", ref_id: &exec.workflow_code, rule_version: Some(exec.version_number),
                        calculation_trace: Some(json!({ "execution_id": exec.id, "node_id": node.id })),
                        idempotency_key: Some(&idem), reason: &reason, actor_role: "SYSTEM", actor_id: &exec.workflow_code, expires_at: exp,
                    }).await?;
                    tx.commit().await?;
                    total_pts += pts;
                    ctx["steps"]["last_points"] = json!(pts);
                    realtime.publish(POINTS_EARNED, Some(exec.tenant_id), Some(mid), json!({ "points_delta": pts, "available_after": res.available_after, "reason": reason }));
                }
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "points_delta": pts, "duration_ms": t0.elapsed().as_millis() as i64 }));
                "next".to_string()
            }
            "action.debit_points" => {
                let mut deducted = 0i64;
                if let Some(mid) = exec.member_id {
                    let req_pts = node.config.get("points").and_then(Value::as_i64).filter(|&v| v > 0)
                        .unwrap_or_else(|| ctx.pointer("/event/original_points_earned").and_then(Value::as_i64).unwrap_or(0));
                    if req_pts > 0 {
                        let tx = db.begin().await?;
                        if let Some(locked) = point_ledger_repository::lock_member_balance(&tx, mid, exec.tenant_id).await? {
                            let (deductible, shortfall) = compute_refund_compensation(req_pts, locked.available_points);
                            if deductible > 0 {
                                let idem = format!("wf:{}:{}", exec.id, node.id);
                                let reason = t_args("svc.workflow.ledger_debit_reason", &[&exec.workflow_name]);
                                append_ledger_and_update_member(&tx, LedgerAppendInput {
                                    tenant_id: exec.tenant_id, member_id: mid, entry_type: "WORKFLOW_DEBIT",
                                    points_delta: -deductible, locked_delta: 0, lifetime_delta: 0, spent_delta_vnd: 0,
                                    ref_type: "WORKFLOW", ref_id: &exec.workflow_code, rule_version: Some(exec.version_number),
                                    calculation_trace: Some(json!({ "shortfall": shortfall })),
                                    idempotency_key: Some(&idem), reason: &reason, actor_role: "SYSTEM", actor_id: &exec.workflow_code, expires_at: None,
                                }).await?;
                                deducted = deductible;
                                total_pts -= deducted;
                            }
                        }
                        tx.commit().await?;
                    }
                }
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "points_delta": -deducted, "duration_ms": t0.elapsed().as_millis() as i64 }));
                "next".to_string()
            }
            "action.issue_voucher" => {
                let mut issued_code = String::new();
                if let Some(mid) = exec.member_id {
                    let reward_code = node.config.get("reward_code").and_then(Value::as_str);
                    if let Some(rw) = workflow_repository::find_reward_for_voucher_action(db, exec.tenant_id, reward_code).await? {
                        if rw.stock_total - rw.stock_reserved > 0 {
                            let tx = db.begin().await?;
                            let code = generate_one_time_code();
                            let ttl_days = node.config.get("ttl_days").and_then(Value::as_i64).unwrap_or(7).max(1);
                            redemption_repository::insert_redemption(&tx, exec.tenant_id, mid, rw.id, &code, rw.points_cost.max(1), STATUS_RESERVED, Utc::now() + Duration::days(ttl_days)).await?;
                            reward_repository::increment_reward_reserved(&tx, rw.id, exec.tenant_id).await?;
                            tx.commit().await?;
                            issued_code = code;
                            total_vch += 1;
                            ctx["steps"]["last_voucher_code"] = json!(issued_code);
                        }
                    }
                }
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "voucher_code": issued_code, "duration_ms": t0.elapsed().as_millis() as i64 }));
                "next".to_string()
            }
            "action.upgrade_tier" => {
                let target = node.config.get("target_tier").and_then(Value::as_str).unwrap_or("GOLD").to_ascii_uppercase();
                if let Some(mid) = exec.member_id {
                    let tx = db.begin().await?;
                    if let Some(m) = point_ledger_repository::lock_member_balance(&tx, mid, exec.tenant_id).await? {
                        point_ledger_repository::update_member_balances(&tx, mid, exec.tenant_id, m.available_points, m.locked_points, m.lifetime_points, m.total_spent_vnd, &target).await?;
                        let reason = t_args("svc.workflow.tier_upgraded_reason", &[&target, &exec.workflow_name]);
                        write_audit_log(&tx, exec.tenant_id, "SYSTEM", &exec.workflow_code, "WORKFLOW_TIER_UPGRADED", "MEMBER", &mid.to_string(), &reason, None, Some(json!({ "tier": target }))).await?;
                    }
                    tx.commit().await?;
                    ctx["member"]["tier"] = json!(target);
                }
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "target_tier": target, "duration_ms": t0.elapsed().as_millis() as i64 }));
                "next".to_string()
            }
            "action.send_notification" => {
                let tpl = node.config.get("message_template").and_then(Value::as_str).unwrap_or("Workflow notification");
                let rendered = render_template_str(tpl, &ctx);
                total_noti += 1;
                realtime.publish(WORKFLOW_EXECUTED, Some(exec.tenant_id), exec.member_id, json!({ "workflow_code": exec.workflow_code, "workflow_name": exec.workflow_name, "message": rendered, "points_delta": total_pts }));
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "message": rendered, "duration_ms": t0.elapsed().as_millis() as i64 }));
                "next".to_string()
            }
            "control.stop" => {
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "STOPPED", "duration_ms": t0.elapsed().as_millis() as i64 }));
                break;
            }
            _ => {
                logs.push(json!({ "node_id": node.id, "type": node.node_type, "label": node.label, "status": "SUCCESS", "duration_ms": t0.elapsed().as_millis() as i64 }));
                "next".to_string()
            }
        };

        if let Some(edge) = def.edges.iter().find(|e| e.source == node.id && (e.source_handle == next_handle || e.source_handle == "next")) {
            curr_id = Some(edge.target.clone());
        }
    }

    let finished = workflow_repository::update_execution(db, exec, "COMPLETED", None, None, total_pts, total_vch, total_noti, ctx, Value::Array(logs), "").await?;
    workflow_repository::bump_workflow_stats(db, finished.tenant_id, finished.workflow_id, true).await?;
    Ok(finished)
}

pub async fn wake_due_delayed_workflows(
    db: &DatabaseConnection,
    realtime: &RealtimeHub,
) -> Result<usize, AppError> {
    try_service("workflow_action_exec::wake_due_delayed_workflows", async {
        let due = workflow_repository::claim_due_waiting_executions(db, 20).await?;
        let mut resumed = 0usize;
        for exec in due {
            let def_json = match workflow_repository::find_version(db, exec.tenant_id, exec.workflow_id, exec.version_number).await? {
                Some(v) => v.definition_json,
                None => continue,
            };
            let Ok(def) = parse_definition(&def_json) else { continue };
            let start_node = exec.current_node_id.clone();
            if walk_workflow_dag_live(db, realtime, exec, &def, start_node, true).await.is_ok() {
                resumed += 1;
            }
        }
        Ok(resumed)
    })
    .await
}
