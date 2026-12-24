use serde_json::json;

use super::workflow_templates::{tpl_def, tpl_edge, tpl_node, WorkflowTemplateSpec};

pub fn extra_workflow_templates() -> Vec<WorkflowTemplateSpec> {
    vec![
        WorkflowTemplateSpec {
            template_code: "TPL_CAMPAIGN_X2",
            trigger_type: "trigger.order_completed",
            category: "CAMPAIGN",
            execution_priority: 5,
            stacking_mode: "EXCLUSIVE_GROUP",
            exclusivity_group: Some("PROMO_MULTIPLIER"),
            re_entry_policy: "ALLOW_ALWAYS",
            cooldown_days: 0,
            definition: tpl_def(
                vec![
                    tpl_node("n_trg", "trigger.order_completed", "Order Completed", 260.0, 40.0, json!({})),
                    tpl_node("n_cond", "control.if_else", "Order >= 200K VND", 260.0, 170.0, json!({
                        "condition_group": { "op": "AND", "rules": [{ "field": "order.amount_vnd", "operator": "GTE", "value": 200000 }] }
                    })),
                    tpl_node("n_pts", "action.credit_points", "Double Points Bonus", 120.0, 320.0, json!({
                        "mode": "FORMULA", "vnd_per_point": 10000, "multiplier": 2.0, "max_points_cap": 300, "expiry_days": 180
                    })),
                    tpl_node("n_noti", "action.send_notification", "Notify x2 Campaign", 120.0, 450.0, json!({
                        "channels": ["MINIAPP_INAPP"], "message_template": "Double points active! +{{steps.last_points}} bonus points added."
                    })),
                ],
                vec![tpl_edge("e1", "n_trg", "next", "n_cond"), tpl_edge("e2", "n_cond", "true", "n_pts"), tpl_edge("e3", "n_pts", "next", "n_noti")],
            ),
        },
        WorkflowTemplateSpec {
            template_code: "TPL_REFERRAL_FIRST_ORDER",
            trigger_type: "trigger.order_completed",
            category: "GROWTH",
            execution_priority: 25,
            stacking_mode: "STACKABLE",
            exclusivity_group: None,
            re_entry_policy: "ONCE_PER_MEMBER",
            cooldown_days: 0,
            definition: tpl_def(
                vec![
                    tpl_node("n_trg", "trigger.order_completed", "First Order Completed", 260.0, 40.0, json!({})),
                    tpl_node("n_cond", "control.if_else", "First Order >= 100K & Referred", 260.0, 170.0, json!({
                        "condition_group": { "op": "AND", "rules": [
                            { "field": "order.amount_vnd", "operator": "GTE", "value": 100000 },
                            { "field": "member.has_referrer", "operator": "EQ", "value": true }
                        ]}
                    })),
                    tpl_node("n_pts", "action.credit_points", "Bonus +40 Referral Pts", 120.0, 320.0, json!({ "mode": "FIXED", "points": 40, "expiry_days": 365 })),
                    tpl_node("n_noti", "action.send_notification", "Notify Referral Bonus", 120.0, 450.0, json!({
                        "channels": ["MINIAPP_INAPP"], "message_template": "Referral reward unlocked! +{{steps.last_points}} points."
                    })),
                ],
                vec![tpl_edge("e1", "n_trg", "next", "n_cond"), tpl_edge("e2", "n_cond", "true", "n_pts"), tpl_edge("e3", "n_pts", "next", "n_noti")],
            ),
        },
        WorkflowTemplateSpec {
            template_code: "TPL_REFUND_COMPENSATE",
            trigger_type: "trigger.order_refunded",
            category: "SAFETY",
            execution_priority: 1,
            stacking_mode: "STACKABLE",
            exclusivity_group: None,
            re_entry_policy: "ALLOW_ALWAYS",
            cooldown_days: 0,
            definition: tpl_def(
                vec![
                    tpl_node("n_trg", "trigger.order_refunded", "Order Refunded", 260.0, 40.0, json!({})),
                    tpl_node("n_deb", "action.debit_points", "Safe Reverse Points", 260.0, 180.0, json!({ "mode": "PROPORTIONAL", "points": 0 })),
                    tpl_node("n_hist", "action.write_history", "Audit Refund Reversal", 260.0, 320.0, json!({ "tag": "REFUND_COMPENSATED" })),
                ],
                vec![tpl_edge("e1", "n_trg", "next", "n_deb"), tpl_edge("e2", "n_deb", "next", "n_hist")],
            ),
        },
        WorkflowTemplateSpec {
            template_code: "TPL_VOUCHER_EXPIRY_48H",
            trigger_type: "trigger.points_expiring",
            category: "RETENTION",
            execution_priority: 60,
            stacking_mode: "STACKABLE",
            exclusivity_group: None,
            re_entry_policy: "COOLDOWN_DAYS",
            cooldown_days: 7,
            definition: tpl_def(
                vec![
                    tpl_node("n_trg", "trigger.points_expiring", "Points / Voucher Expiring", 260.0, 40.0, json!({ "hours_before": 48 })),
                    tpl_node("n_quiet", "delay.quiet_hours_guard", "Quiet Hours 08:00-21:00", 260.0, 170.0, json!({ "allowed_from": 8, "allowed_to": 21 })),
                    tpl_node("n_noti", "action.send_notification", "Remind Before Expiry", 260.0, 300.0, json!({
                        "channels": ["ZALO_OA_UID", "MINIAPP_INAPP"],
                        "message_template": "Hi {{member.full_name}}, redeem your expiring rewards within 48h!"
                    })),
                ],
                vec![tpl_edge("e1", "n_trg", "next", "n_quiet"), tpl_edge("e2", "n_quiet", "next", "n_noti")],
            ),
        },
        WorkflowTemplateSpec {
            template_code: "TPL_VIP_CONCIERGE",
            trigger_type: "trigger.order_completed",
            category: "VIP",
            execution_priority: 15,
            stacking_mode: "STACKABLE",
            exclusivity_group: None,
            re_entry_policy: "COOLDOWN_DAYS",
            cooldown_days: 14,
            definition: tpl_def(
                vec![
                    tpl_node("n_trg", "trigger.order_completed", "VIP Order Completed", 260.0, 40.0, json!({})),
                    tpl_node("n_cond", "control.if_else", "DIAMOND & Order >= 2M", 260.0, 170.0, json!({
                        "condition_group": { "op": "AND", "rules": [
                            { "field": "member.tier", "operator": "EQ", "value": "DIAMOND" },
                            { "field": "order.amount_vnd", "operator": "GTE", "value": 2000000 }
                        ]}
                    })),
                    tpl_node("n_wh", "action.outbound_webhook", "Notify CRM Concierge", 120.0, 310.0, json!({ "url": "https://hooks.primeralabs.vn/vip-concierge" })),
                    tpl_node("n_delay", "delay.duration", "Wait 3 Days", 120.0, 440.0, json!({ "duration_seconds": 259200 })),
                    tpl_node("n_pts", "action.credit_points", "Thank You +100 pts", 120.0, 570.0, json!({ "mode": "FIXED", "points": 100, "expiry_days": 365 })),
                ],
                vec![tpl_edge("e1", "n_trg", "next", "n_cond"), tpl_edge("e2", "n_cond", "true", "n_wh"), tpl_edge("e3", "n_wh", "next", "n_delay"), tpl_edge("e4", "n_delay", "next", "n_pts")],
            ),
        },
    ]
}
