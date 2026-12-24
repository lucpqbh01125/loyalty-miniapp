use std::collections::{HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodePosition {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowNode {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: String,
    #[serde(default)]
    pub label: String,
    #[serde(default = "default_pos")]
    pub position: NodePosition,
    #[serde(default = "default_obj")]
    pub config: Value,
}

fn default_pos() -> NodePosition {
    NodePosition { x: 240.0, y: 60.0 }
}

fn default_obj() -> Value {
    json!({})
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowEdge {
    pub id: String,
    pub source: String,
    #[serde(rename = "sourceHandle", default = "default_handle")]
    pub source_handle: String,
    pub target: String,
}

fn default_handle() -> String {
    "next".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowSettings {
    #[serde(default = "default_tz")]
    pub timezone: String,
    #[serde(default = "default_cap")]
    pub max_points_cap_per_execution: i64,
}

fn default_tz() -> String {
    "Asia/Ho_Chi_Minh".to_string()
}

fn default_cap() -> i64 {
    5000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDefinition {
    #[serde(default = "default_schema_ver")]
    pub schema_version: String,
    #[serde(default)]
    pub settings: WorkflowSettings,
    #[serde(default)]
    pub nodes: Vec<WorkflowNode>,
    #[serde(default)]
    pub edges: Vec<WorkflowEdge>,
}

fn default_schema_ver() -> String {
    "1.0".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ValidationIssue {
    pub node_id: Option<String>,
    pub code: String,
    pub message: String,
}

pub fn parse_definition(raw: &Value) -> Result<WorkflowDefinition, String> {
    serde_json::from_value::<WorkflowDefinition>(raw.clone()).map_err(|e| e.to_string())
}

pub fn extract_trigger_type(def: &WorkflowDefinition) -> Option<String> {
    def.nodes
        .iter()
        .find(|n| n.node_type.starts_with("trigger."))
        .map(|n| n.node_type.clone())
}

fn is_ssrf_blocked_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    if !lower.starts_with("https://") {
        return true;
    }
    let host = lower
        .trim_start_matches("https://")
        .split(['/', ':', '?'])
        .next()
        .unwrap_or("");
    host.is_empty()
        || host == "localhost"
        || host.starts_with("127.")
        || host.starts_with("10.")
        || host.starts_with("192.168.")
        || host.starts_with("169.254.")
        || host == "0.0.0.0"
        || host.ends_with(".local")
}

pub fn validate_workflow_dag(def: &WorkflowDefinition) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    if def.nodes.is_empty() {
        issues.push(ValidationIssue {
            node_id: None,
            code: "EMPTY_GRAPH".into(),
            message: "Workflow must contain at least one Trigger node".into(),
        });
        return issues;
    }

    let mut node_ids: HashSet<&str> = HashSet::new();
    let mut triggers: Vec<&WorkflowNode> = Vec::new();
    for node in &def.nodes {
        if !node_ids.insert(node.id.as_str()) {
            issues.push(ValidationIssue { node_id: Some(node.id.clone()), code: "DUPLICATE_NODE_ID".into(), message: format!("Duplicate node id '{}'", node.id) });
        }
        if node.node_type.starts_with("trigger.") { triggers.push(node); }
        validate_node_config(node, &mut issues);
    }
    if triggers.len() != 1 {
        issues.push(ValidationIssue { node_id: triggers.first().map(|n| n.id.clone()), code: "TRIGGER_COUNT_INVALID".into(), message: format!("Expected 1 trigger, found {}", triggers.len()) });
    }
    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut in_degree: HashMap<&str, usize> = node_ids.iter().map(|id| (*id, 0usize)).collect();
    for edge in &def.edges {
        if !node_ids.contains(edge.source.as_str()) || !node_ids.contains(edge.target.as_str()) {
            issues.push(ValidationIssue { node_id: Some(edge.source.clone()), code: "BROKEN_EDGE".into(), message: format!("Edge '{}' references missing node", edge.id) });
            continue;
        }
        adj.entry(edge.source.as_str()).or_default().push(edge.target.as_str());
        *in_degree.entry(edge.target.as_str()).or_insert(0) += 1;
    }
    let mut q: VecDeque<&str> = in_degree.iter().filter(|(_, &deg)| deg == 0).map(|(&id, _)| id).collect();
    let mut visited = 0usize;
    while let Some(u) = q.pop_front() {
        visited += 1;
        if let Some(neighbors) = adj.get(u) {
            for &v in neighbors {
                if let Some(deg) = in_degree.get_mut(v) {
                    *deg -= 1;
                    if *deg == 0 { q.push_back(v); }
                }
            }
        }
    }
    if visited < node_ids.len() {
        issues.push(ValidationIssue { node_id: None, code: "DAG_CYCLE_DETECTED".into(), message: "Workflow graph contains a cycle".into() });
    }

    if let Some(root) = triggers.first() {
        let mut reachable: HashSet<&str> = HashSet::from([root.id.as_str()]);
        let mut bfs = VecDeque::from([root.id.as_str()]);
        while let Some(curr) = bfs.pop_front() {
            if let Some(neighbors) = adj.get(curr) {
                for &nxt in neighbors {
                    if reachable.insert(nxt) { bfs.push_back(nxt); }
                }
            }
        }
        for node in &def.nodes {
            if !reachable.contains(node.id.as_str()) {
                issues.push(ValidationIssue { node_id: Some(node.id.clone()), code: "ORPHAN_NODE".into(), message: format!("Node '{}' is not connected from Trigger", node.label) });
            }
        }
    }
    issues
}

fn validate_node_config(node: &WorkflowNode, issues: &mut Vec<ValidationIssue>) {
    match node.node_type.as_str() {
        "action.credit_points" => {
            let mode = node.config.get("mode").and_then(Value::as_str).unwrap_or("FIXED");
            let pts = node.config.get("points").and_then(Value::as_i64).unwrap_or(0);
            let vnd = node.config.get("vnd_per_point").and_then(Value::as_i64).unwrap_or(0);
            if mode == "FIXED" && pts <= 0 {
                issues.push(ValidationIssue { node_id: Some(node.id.clone()), code: "INVALID_POINTS_CONFIG".into(), message: "Fixed credit points must be > 0".into() });
            } else if mode == "FORMULA" && vnd <= 0 {
                issues.push(ValidationIssue { node_id: Some(node.id.clone()), code: "INVALID_FORMULA_CONFIG".into(), message: "Formula vnd_per_point must be > 0".into() });
            }
        }
        "action.upgrade_tier" => {
            let tier = node.config.get("target_tier").and_then(Value::as_str).unwrap_or("");
            if !matches!(tier, "GOLD" | "DIAMOND") {
                issues.push(ValidationIssue { node_id: Some(node.id.clone()), code: "INVALID_TARGET_TIER".into(), message: "Target tier must be GOLD or DIAMOND".into() });
            }
        }
        "action.outbound_webhook" => {
            let url = node.config.get("url").and_then(Value::as_str).unwrap_or("");
            if is_ssrf_blocked_url(url) {
                issues.push(ValidationIssue { node_id: Some(node.id.clone()), code: "SSRF_OR_INVALID_URL".into(), message: "Webhook URL must be public HTTPS".into() });
            }
        }
        "delay.duration" => {
            let secs = node.config.get("duration_seconds").and_then(Value::as_i64).unwrap_or(0);
            if secs <= 0 || secs > 90 * 86_400 {
                issues.push(ValidationIssue { node_id: Some(node.id.clone()), code: "INVALID_DELAY_DURATION".into(), message: "Delay duration must be between 1 second and 90 days".into() });
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_cycle_and_orphan_and_ssrf() {
        let cyclic = WorkflowDefinition {
            schema_version: "1.0".into(),
            settings: WorkflowSettings::default(),
            nodes: vec![
                WorkflowNode { id: "t".into(), node_type: "trigger.order_completed".into(), label: "T".into(), position: default_pos(), config: json!({}) },
                WorkflowNode { id: "a".into(), node_type: "action.outbound_webhook".into(), label: "W".into(), position: default_pos(), config: json!({ "url": "http://127.0.0.1:8080" }) },
                WorkflowNode { id: "b".into(), node_type: "control.stop".into(), label: "Orphan".into(), position: default_pos(), config: json!({}) },
            ],
            edges: vec![
                WorkflowEdge { id: "e1".into(), source: "t".into(), source_handle: "next".into(), target: "a".into() },
                WorkflowEdge { id: "e2".into(), source: "a".into(), source_handle: "next".into(), target: "t".into() },
            ],
        };
        let errs = validate_workflow_dag(&cyclic);
        assert!(errs.iter().any(|e| e.code == "DAG_CYCLE_DETECTED"));
        assert!(errs.iter().any(|e| e.code == "ORPHAN_NODE"));
        assert!(errs.iter().any(|e| e.code == "SSRF_OR_INVALID_URL"));
    }
}
