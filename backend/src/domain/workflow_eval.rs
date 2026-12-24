use serde_json::{json, Value};

fn resolve_path<'a>(ctx: &'a Value, path: &str) -> Option<&'a Value> {
    let mut curr = ctx;
    for part in path.split('.') {
        curr = curr.get(part)?;
    }
    Some(curr)
}

fn as_f64_lossy(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

fn as_str_upper(v: &Value) -> String {
    match v {
        Value::String(s) => s.trim().to_ascii_uppercase(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string().to_ascii_uppercase(),
        _ => String::new(),
    }
}

fn evaluate_leaf(rule: &Value, ctx: &Value) -> bool {
    let field = rule.get("field").and_then(Value::as_str).unwrap_or("");
    let op = rule
        .get("operator")
        .and_then(Value::as_str)
        .unwrap_or("EQ")
        .to_ascii_uppercase();
    let expected = rule.get("value").unwrap_or(&Value::Null);
    let actual_opt = resolve_path(ctx, field);

    match op.as_str() {
        "EXISTS" | "IS_NOT_NULL" => actual_opt.is_some_and(|v| !v.is_null()),
        "CONTAINS_ANY_SKU" => {
            let Some(items) = actual_opt.and_then(Value::as_array) else {
                return false;
            };
            let target = as_str_upper(expected);
            items.iter().any(|it| {
                let sku = it
                    .get("sku_code")
                    .or_else(|| it.get("product_code"))
                    .map(as_str_upper)
                    .unwrap_or_default();
                !target.is_empty() && sku == target
            })
        }
        "CONTAINS_CATEGORY" => {
            let Some(items) = actual_opt.and_then(Value::as_array) else {
                return false;
            };
            let target = as_str_upper(expected);
            items.iter().any(|it| {
                let cat = it.get("category").map(as_str_upper).unwrap_or_default();
                !target.is_empty() && cat.contains(&target)
            })
        }
        "IN" => {
            let Some(actual) = actual_opt else {
                return false;
            };
            let act = as_str_upper(actual);
            if let Some(arr) = expected.as_array() {
                arr.iter().any(|x| as_str_upper(x) == act)
            } else {
                as_str_upper(expected)
                    .split(',')
                    .map(str::trim)
                    .any(|x| !x.is_empty() && x == act)
            }
        }
        "GT" | "GTE" | "LT" | "LTE" => {
            let (Some(a), Some(b)) = (actual_opt.and_then(as_f64_lossy), as_f64_lossy(expected))
            else {
                return false;
            };
            match op.as_str() {
                "GT" => a > b,
                "GTE" => a >= b,
                "LT" => a < b,
                _ => a <= b,
            }
        }
        "NEQ" => actual_opt.map(as_str_upper).unwrap_or_default() != as_str_upper(expected),
        _ => actual_opt.map(as_str_upper).unwrap_or_default() == as_str_upper(expected),
    }
}

pub fn evaluate_condition_group(group: &Value, ctx: &Value, depth: usize) -> bool {
    if depth > 3 {
        return false;
    }
    let Some(rules) = group.get("rules").and_then(Value::as_array) else {
        return true;
    };
    if rules.is_empty() {
        return true;
    }
    let op = group
        .get("op")
        .and_then(Value::as_str)
        .unwrap_or("AND")
        .to_ascii_uppercase();

    let eval_item = |item: &Value| {
        if item.get("rules").is_some() {
            evaluate_condition_group(item, ctx, depth + 1)
        } else {
            evaluate_leaf(item, ctx)
        }
    };

    match op.as_str() {
        "OR" => rules.iter().any(eval_item),
        "NOT" => !rules.iter().all(eval_item),
        _ => rules.iter().all(eval_item),
    }
}

pub fn render_template_str(template: &str, ctx: &Value) -> String {
    let mut out = template.to_string();
    let tokens = [
        ("{{member.full_name}}", "member.full_name"),
        ("{{member.member_code}}", "member.member_code"),
        ("{{member.tier}}", "member.tier"),
        ("{{event.external_order_id}}", "event.external_order_id"),
        ("{{event.amount_vnd}}", "event.amount_vnd"),
        ("{{steps.last_points}}", "steps.last_points"),
        ("{{steps.last_voucher_code}}", "steps.last_voucher_code"),
    ];
    for (needle, path) in tokens {
        if out.contains(needle) {
            let val = resolve_path(ctx, path)
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => b.to_string(),
                    _ => String::new(),
                })
                .unwrap_or_default();
            out = out.replace(needle, &val);
        }
    }
    out
}

pub fn extract_webhook_order_enrichment(vendor: &str, raw: &Value) -> (Option<String>, Value) {
    let v_up = vendor.trim().to_ascii_uppercase();
    if v_up == "KIOTVIET" {
        let data = raw
            .get("Notifications")
            .and_then(|n| n.get(0))
            .and_then(|n| n.get("Data"))
            .and_then(|d| d.get(0))
            .unwrap_or(raw);
        let branch = data
            .get("BranchName")
            .or_else(|| data.get("branchId"))
            .map(|v| v.to_string().trim_matches('"').to_string());
        let items = data
            .get("InvoiceDetails")
            .or_else(|| data.get("invoiceDetails"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|it| {
                        json!({
                            "sku_code": it.get("ProductCode").or_else(|| it.get("productCodeSP")).unwrap_or(&Value::Null),
                            "category": it.get("CategoryName").or_else(|| it.get("category")).unwrap_or(&Value::Null),
                            "quantity": it.get("Quantity").or_else(|| it.get("quantity")).unwrap_or(&json!(1))
                        })
                    })
                    .collect::<Vec<Value>>()
            })
            .unwrap_or_default();
        return (branch, Value::Array(items));
    }

    let branch = raw
        .get("location_id")
        .or_else(|| raw.get("store_code"))
        .map(|v| v.to_string().trim_matches('"').to_string());
    let items = raw
        .get("line_items")
        .or_else(|| raw.get("items"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|it| {
                    json!({
                        "sku_code": it.get("sku").or_else(|| it.get("sku_code")).unwrap_or(&Value::Null),
                        "category": it.get("product_type").or_else(|| it.get("category")).unwrap_or(&Value::Null),
                        "quantity": it.get("quantity").unwrap_or(&json!(1))
                    })
                })
                .collect::<Vec<Value>>()
        })
        .unwrap_or_default();
    (branch, Value::Array(items))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_nested_and_or_with_sku_and_template() {
        let ctx = json!({
            "order": {
                "amount_vnd": 600000,
                "items": [{ "sku_code": "CF-001", "category": "CA_PHE_HAT", "quantity": 2 }]
            },
            "member": { "full_name": "An", "tier": "GOLD", "available_points": 500 },
            "steps": { "last_points": 120 }
        });
        let cond = json!({
            "op": "AND",
            "rules": [
                { "field": "order.amount_vnd", "operator": "GTE", "value": 500000 },
                { "field": "order.items", "operator": "CONTAINS_CATEGORY", "value": "CA_PHE_HAT" },
                {
                    "op": "OR",
                    "rules": [
                        { "field": "member.tier", "operator": "EQ", "value": "GOLD" },
                        { "field": "member.tier", "operator": "EQ", "value": "DIAMOND" }
                    ]
                }
            ]
        });
        assert!(evaluate_condition_group(&cond, &ctx, 0));
        assert_eq!(
            render_template_str("Hi {{member.full_name}} +{{steps.last_points}}", &ctx),
            "Hi An +120"
        );
    }
}
