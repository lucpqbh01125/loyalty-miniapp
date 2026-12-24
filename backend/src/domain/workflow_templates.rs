use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowTemplateSpec {
    pub template_code: &'static str,
    pub trigger_type: &'static str,
    pub category: &'static str,
    pub execution_priority: i32,
    pub stacking_mode: &'static str,
    pub exclusivity_group: Option<&'static str>,
    pub re_entry_policy: &'static str,
    pub cooldown_days: i32,
    pub definition: Value,
}

pub(crate) fn tpl_node(id: &str, t: &str, label: &str, x: f64, y: f64, config: Value) -> Value {
    json!({ "id": id, "type": t, "label": label, "position": { "x": x, "y": y }, "config": config })
}

pub(crate) fn tpl_edge(id: &str, s: &str, h: &str, target: &str) -> Value {
    json!({ "id": id, "source": s, "sourceHandle": h, "target": target })
}

pub(crate) fn tpl_def(nodes: Vec<Value>, edges: Vec<Value>) -> Value {
    json!({
        "schema_version": "1.0",
        "settings": { "timezone": "Asia/Ho_Chi_Minh", "max_points_cap_per_execution": 5000 },
        "nodes": nodes,
        "edges": edges
    })
}

pub fn all_workflow_templates() -> Vec<WorkflowTemplateSpec> {
    let mut list = vec![
        WorkflowTemplateSpec {
            template_code: "TPL_POST_PURCHASE_POINTS",
            trigger_type: "trigger.order_completed",
            category: "EARN",
            execution_priority: 10,
            stacking_mode: "EXCLUSIVE_GROUP",
            exclusivity_group: Some("BASE_EARN"),
            re_entry_policy: "ALLOW_ALWAYS",
            cooldown_days: 0,
            definition: tpl_def(
                vec![
                    tpl_node("n_trg", "trigger.order_completed", "Order Completed", 260.0, 40.0, json!({})),
                    tpl_node("n_cond", "control.if_else", "Amount >= 50,000 VND", 260.0, 170.0, json!({
                        "condition_group": { "op": "AND", "rules": [{ "field": "order.amount_vnd", "operator": "GTE", "value": 50000 }] }
                    })),
                    tpl_node("n_pts", "action.credit_points", "Credit Formula Points", 100.0, 320.0, json!({
                        "mode": "FORMULA", "vnd_per_point": 10000, "multiplier": 1.0, "max_points_cap": 500, "expiry_days": 365
                    })),
                    tpl_node("n_noti", "action.send_notification", "Notify Points Earned", 100.0, 460.0, json!({
                        "channels": ["ZALO_ZNS", "MINIAPP_INAPP"],
                        "message_template": "Thanks {{member.full_name}}! Earned +{{steps.last_points}} pts on {{event.external_order_id}}."
                    })),
                    tpl_node("n_stop", "control.stop", "Below Minimum", 430.0, 320.0, json!({ "reason": "BELOW_MIN_AMOUNT" })),
                ],
                vec![
                    tpl_edge("e1", "n_trg", "next", "n_cond"),
                    tpl_edge("e2", "n_cond", "true", "n_pts"),
                    tpl_edge("e3", "n_cond", "false", "n_stop"),
                    tpl_edge("e4", "n_pts", "next", "n_noti"),
                ],
            ),
        },
        WorkflowTemplateSpec {
            template_code: "TPL_REDEEM_REMINDER",
            trigger_type: "trigger.redemption_created",
            category: "RETENTION",
            execution_priority: 30,
            stacking_mode: "STACKABLE",
            exclusivity_group: None,
            re_entry_policy: "ALLOW_ALWAYS",
            cooldown_days: 0,
            definition: tpl_def(
                vec![
                    tpl_node("n_trg", "trigger.redemption_created", "Reward Reserved", 260.0, 40.0, json!({})),
                    tpl_node("n_noti1", "action.send_notification", "Send 1-Time Code", 260.0, 170.0, json!({
                        "channels": ["MINIAPP_INAPP"], "message_template": "Reward reserved! Show your code at counter within 15 minutes."
                    })),
                    tpl_node("n_delay", "delay.duration", "Wait 10 Minutes", 260.0, 300.0, json!({ "duration_seconds": 600 })),
                    tpl_node("n_noti2", "action.send_notification", "Remind Before Expiry", 260.0, 430.0, json!({
                        "channels": ["MINIAPP_INAPP"], "message_template": "Your voucher expires in 5 minutes. Visit counter now!"
                    })),
                ],
                vec![tpl_edge("e1", "n_trg", "next", "n_noti1"), tpl_edge("e2", "n_noti1", "next", "n_delay"), tpl_edge("e3", "n_delay", "next", "n_noti2")],
            ),
        },
        WorkflowTemplateSpec {
            template_code: "TPL_AUTO_VIP_UPGRADE",
            trigger_type: "trigger.order_completed",
            category: "VIP",
            execution_priority: 20,
            stacking_mode: "STACKABLE",
            exclusivity_group: None,
            re_entry_policy: "ONCE_PER_MEMBER",
            cooldown_days: 0,
            definition: tpl_def(
                vec![
                    tpl_node("n_trg", "trigger.order_completed", "Order Completed", 260.0, 40.0, json!({})),
                    tpl_node("n_cond", "control.if_else", "Spent >= 5M & Standard", 260.0, 170.0, json!({
                        "condition_group": { "op": "AND", "rules": [
                            { "field": "member.total_spent_vnd", "operator": "GTE", "value": 5000000 },
                            { "field": "member.tier", "operator": "EQ", "value": "STANDARD" }
                        ]}
                    })),
                    tpl_node("n_tier", "action.upgrade_tier", "Upgrade to GOLD", 120.0, 320.0, json!({ "target_tier": "GOLD" })),
                    tpl_node("n_vch", "action.issue_voucher", "Issue VIP Welcome Voucher", 120.0, 450.0, json!({ "ttl_days": 30 })),
                    tpl_node("n_noti", "action.send_notification", "Notify VIP Upgrade", 120.0, 580.0, json!({
                        "channels": ["ZALO_ZNS", "MINIAPP_INAPP"],
                        "message_template": "Congrats {{member.full_name}}! Upgraded to GOLD with voucher {{steps.last_voucher_code}}."
                    })),
                ],
                vec![tpl_edge("e1", "n_trg", "next", "n_cond"), tpl_edge("e2", "n_cond", "true", "n_tier"), tpl_edge("e3", "n_tier", "next", "n_vch"), tpl_edge("e4", "n_vch", "next", "n_noti")],
            ),
        },
        WorkflowTemplateSpec {
            template_code: "TPL_BIRTHDAY_GIFT",
            trigger_type: "trigger.member_birthday",
            category: "RETENTION",
            execution_priority: 40,
            stacking_mode: "STACKABLE",
            exclusivity_group: None,
            re_entry_policy: "COOLDOWN_DAYS",
            cooldown_days: 300,
            definition: tpl_def(
                vec![
                    tpl_node("n_trg", "trigger.member_birthday", "Member Birthday", 260.0, 40.0, json!({ "days_before": 3 })),
                    tpl_node("n_sw", "control.switch_tier", "Branch by Tier", 260.0, 170.0, json!({})),
                    tpl_node("n_dmd", "action.credit_points", "Diamond +200 pts", 60.0, 320.0, json!({ "mode": "FIXED", "points": 200, "expiry_days": 180 })),
                    tpl_node("n_gld", "action.credit_points", "Gold +100 pts", 260.0, 320.0, json!({ "mode": "FIXED", "points": 100, "expiry_days": 180 })),
                    tpl_node("n_std", "action.credit_points", "Standard +50 pts", 460.0, 320.0, json!({ "mode": "FIXED", "points": 50, "expiry_days": 180 })),
                    tpl_node("n_noti", "action.send_notification", "Birthday Wishes", 260.0, 470.0, json!({
                        "channels": ["ZALO_ZNS", "MINIAPP_INAPP"],
                        "message_template": "Happy Birthday {{member.full_name}}! Enjoy +{{steps.last_points}} bonus points."
                    })),
                ],
                vec![
                    tpl_edge("e1", "n_trg", "next", "n_sw"), tpl_edge("e2", "n_sw", "DIAMOND", "n_dmd"),
                    tpl_edge("e3", "n_sw", "GOLD", "n_gld"), tpl_edge("e4", "n_sw", "STANDARD", "n_std"),
                    tpl_edge("e5", "n_dmd", "next", "n_noti"), tpl_edge("e6", "n_gld", "next", "n_noti"), tpl_edge("e7", "n_std", "next", "n_noti"),
                ],
            ),
        },
        WorkflowTemplateSpec {
            template_code: "TPL_WINBACK_30D",
            trigger_type: "trigger.member_inactive",
            category: "RETENTION",
            execution_priority: 50,
            stacking_mode: "STACKABLE",
            exclusivity_group: None,
            re_entry_policy: "COOLDOWN_DAYS",
            cooldown_days: 45,
            definition: tpl_def(
                vec![
                    tpl_node("n_trg", "trigger.member_inactive", "Inactive 30 Days", 260.0, 40.0, json!({ "inactive_days": 30 })),
                    tpl_node("n_quiet", "delay.quiet_hours_guard", "Quiet Hours 08:00-21:00", 260.0, 170.0, json!({ "allowed_from": 8, "allowed_to": 21 })),
                    tpl_node("n_vch", "action.issue_voucher", "Issue Win-back Voucher", 260.0, 300.0, json!({ "ttl_days": 7 })),
                    tpl_node("n_noti", "action.send_notification", "Send Win-back ZNS", 260.0, 430.0, json!({
                        "channels": ["ZALO_ZNS", "MINIAPP_INAPP"],
                        "message_template": "We miss you {{member.full_name}}! Use voucher {{steps.last_voucher_code}} within 7 days."
                    })),
                ],
                vec![tpl_edge("e1", "n_trg", "next", "n_quiet"), tpl_edge("e2", "n_quiet", "next", "n_vch"), tpl_edge("e3", "n_vch", "next", "n_noti")],
            ),
        },
    ];
    list.extend(super::workflow_templates_ext::extra_workflow_templates());
    list
}

pub fn find_template_by_code(code: &str) -> Option<WorkflowTemplateSpec> {
    let target = code.trim().to_ascii_uppercase();
    all_workflow_templates().into_iter().find(|t| t.template_code == target)
}
