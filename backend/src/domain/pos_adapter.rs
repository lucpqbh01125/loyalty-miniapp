use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum PosWebhookAction {
    #[serde(rename = "ORDER_PAID")]
    OrderPaid,
    #[serde(rename = "ORDER_REFUNDED")]
    OrderRefunded,
}

impl PosWebhookAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OrderPaid => "ORDER_PAID",
            Self::OrderRefunded => "ORDER_REFUNDED",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct NormalizedPosWebhook {
    pub vendor: String,
    pub action: PosWebhookAction,
    pub external_order_id: String,
    pub amount_vnd: i64,
    pub points_to_deduct: Option<i64>,
    pub phone: Option<String>,
    pub member_code: Option<String>,
    pub customer_name: Option<String>,
    pub idempotency_key: String,
}

fn str_val(v: Option<&Value>) -> Option<String> {
    v.and_then(|x| match x {
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() { None } else { Some(t.to_string()) }
        }
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    })
}

fn amount_val(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f.round() as i64)).unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<f64>().map(|f| f.round() as i64).unwrap_or(0),
        _ => 0,
    }
}

fn pick_str(obj: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| str_val(obj.get(*k)))
}

fn pick_amount(obj: &Value, keys: &[&str]) -> i64 {
    keys.iter().map(|k| amount_val(obj.get(*k))).find(|v| *v > 0).unwrap_or(0)
}

fn normalize_phone(raw: Option<String>) -> Option<String> {
    let s = raw?;
    let cleaned: String = s.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
    if cleaned.len() < 8 {
        return None;
    }
    if let Some(rest) = cleaned.strip_prefix("+84") {
        return Some(format!("0{rest}"));
    }
    Some(cleaned)
}

fn parse_kiotviet(raw: &Value) -> (PosWebhookAction, String, i64, Option<String>, Option<String>, Option<String>) {
    let notif = raw.get("Notifications").and_then(|n| n.get(0));
    let data = notif.and_then(|n| n.get("Data")).and_then(|d| d.get(0)).unwrap_or(raw);
    let act_raw = notif.and_then(|n| str_val(n.get("Action"))).or_else(|| pick_str(raw, &["Action", "event_type"])).unwrap_or_default().to_lowercase();
    let action = if act_raw.contains("refund") || act_raw.contains("return") || act_raw.contains("void") {
        PosWebhookAction::OrderRefunded
    } else {
        PosWebhookAction::OrderPaid
    };
    let order_id = pick_str(data, &["Code", "InvoiceCode", "external_order_id", "Id"]).unwrap_or_default();
    let amount = pick_amount(data, &["TotalPayment", "Total", "amount_vnd"]);
    let phone = normalize_phone(pick_str(data, &["ContactNumber", "CustomerPhone", "phone"]));
    let member_code = pick_str(data, &["CustomerCode", "member_code"]);
    let name = pick_str(data, &["CustomerName", "full_name"]);
    (action, order_id, amount, phone, member_code, name)
}

fn parse_sapo_haravan(raw: &Value) -> (PosWebhookAction, String, i64, Option<String>, Option<String>, Option<String>) {
    let status = pick_str(raw, &["financial_status", "event_type", "status"]).unwrap_or_default().to_lowercase();
    let action = if status.contains("refund") || status.contains("cancel") {
        PosWebhookAction::OrderRefunded
    } else {
        PosWebhookAction::OrderPaid
    };
    let order_id = pick_str(raw, &["order_number", "name", "number", "external_order_id", "id"]).unwrap_or_default();
    let amount = pick_amount(raw, &["total_price", "current_total_price", "amount_vnd"]);
    let cust = raw.get("customer");
    let bill = raw.get("billing_address");
    let phone = normalize_phone(
        cust.and_then(|c| pick_str(c, &["phone"])).or_else(|| bill.and_then(|b| pick_str(b, &["phone"]))).or_else(|| pick_str(raw, &["phone"])),
    );
    let first = cust.and_then(|c| pick_str(c, &["first_name"])).unwrap_or_default();
    let last = cust.and_then(|c| pick_str(c, &["last_name"])).unwrap_or_default();
    let joined = format!("{first} {last}").trim().to_string();
    let name = if !joined.is_empty() {
        Some(joined)
    } else {
        cust.and_then(|c| pick_str(c, &["full_name", "name"])).or_else(|| bill.and_then(|b| pick_str(b, &["name"]))).or_else(|| pick_str(raw, &["full_name", "customer_name"]))
    };
    let member_code = pick_str(raw, &["member_code"]);
    (action, order_id, amount, phone, member_code, name)
}

fn parse_pos_generic(raw: &Value) -> (PosWebhookAction, String, i64, Option<String>, Option<String>, Option<String>) {
    let st = pick_str(raw, &["event_type", "status", "action"]).unwrap_or_default().to_lowercase();
    let action = if st.contains("refund") || st.contains("cancel") || st.contains("return") {
        PosWebhookAction::OrderRefunded
    } else {
        PosWebhookAction::OrderPaid
    };
    let order_id = pick_str(raw, &["external_order_id", "tran_id", "bill_code", "order_code", "code"]).unwrap_or_default();
    let amount = pick_amount(raw, &["amount_vnd", "final_amount", "total_amount", "total", "amount"]);
    let phone = normalize_phone(pick_str(raw, &["phone", "customer_phone", "mobile"]));
    let member_code = pick_str(raw, &["member_code", "card_code"]);
    let name = pick_str(raw, &["full_name", "customer_name", "name"]);
    (action, order_id, amount, phone, member_code, name)
}

pub fn normalize_vendor_webhook(vendor: &str, raw: &Value) -> Result<NormalizedPosWebhook, &'static str> {
    let v_up = vendor.trim().to_uppercase();
    let (action, order_id, amount_vnd, phone, member_code, customer_name) = match v_up.as_str() {
        "KIOTVIET" => parse_kiotviet(raw),
        "SAPO" | "HARAVAN" => parse_sapo_haravan(raw),
        _ => parse_pos_generic(raw),
    };
    if order_id.is_empty() {
        return Err("val.webhook.order_id_missing");
    }
    if phone.is_none() && member_code.is_none() {
        return Err("val.webhook.customer_missing");
    }
    if action == PosWebhookAction::OrderPaid && amount_vnd <= 0 {
        return Err("val.webhook.amount_invalid");
    }
    let points_to_deduct = raw.get("points_to_deduct").and_then(|v| v.as_i64()).filter(|p| *p > 0);
    let idempotency_key = format!("wh:{}:{}:{}", v_up.to_lowercase(), action.as_str().to_lowercase(), order_id);
    Ok(NormalizedPosWebhook {
        vendor: v_up,
        action,
        external_order_id: order_id,
        amount_vnd,
        points_to_deduct,
        phone,
        member_code,
        customer_name,
        idempotency_key,
    })
}

pub fn build_sample_vendor_webhook(
    vendor: &str,
    is_refund: bool,
    order_id: &str,
    amount_vnd: i64,
    phone: &str,
    customer_name: &str,
) -> Value {
    match vendor.trim().to_uppercase().as_str() {
        "KIOTVIET" => json!({
            "Id": "kv-hook-2026",
            "Attempt": 1,
            "Notifications": [{
                "Action": if is_refund { "invoice.refund" } else { "invoice.update" },
                "Data": [{
                    "Code": order_id,
                    "Total": amount_vnd,
                    "TotalPayment": amount_vnd,
                    "ContactNumber": phone,
                    "CustomerName": customer_name,
                    "StatusValue": if is_refund { "Refunded" } else { "Completed" }
                }]
            }]
        }),
        "SAPO" | "HARAVAN" => json!({
            "order_number": order_id,
            "total_price": format!("{amount_vnd}.00"),
            "currency": "VND",
            "financial_status": if is_refund { "refunded" } else { "paid" },
            "customer": {
                "phone": phone,
                "first_name": customer_name,
                "last_name": ""
            }
        }),
        "IPOS" | "POSAPP" | "CUKCUK" | "POS365" => json!({
            "tran_id": order_id,
            "final_amount": amount_vnd,
            "status": if is_refund { "REFUNDED" } else { "PAID" },
            "customer_phone": phone,
            "customer_name": customer_name
        }),
        _ => json!({
            "event_type": if is_refund { "ORDER_REFUNDED" } else { "ORDER_PAID" },
            "external_order_id": order_id,
            "amount_vnd": amount_vnd,
            "phone": phone,
            "full_name": customer_name
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_native_kiotviet_and_sapo_and_haravan_and_ipos_webhooks() {
        let kv = build_sample_vendor_webhook("KIOTVIET", false, "HD00881", 350_000, "+84912345678", "Minh Anh");
        let n_kv = normalize_vendor_webhook("KIOTVIET", &kv).expect("kiotviet ok");
        assert_eq!(n_kv.external_order_id, "HD00881");
        assert_eq!(n_kv.amount_vnd, 350_000);
        assert_eq!(n_kv.phone.as_deref(), Some("0912345678"));
        assert_eq!(n_kv.action, PosWebhookAction::OrderPaid);

        let sp = build_sample_vendor_webhook("SAPO", true, "SP-991", 200_000, "0988777666", "Lan Anh");
        let n_sp = normalize_vendor_webhook("SAPO", &sp).expect("sapo refund ok");
        assert_eq!(n_sp.action, PosWebhookAction::OrderRefunded);
        assert_eq!(n_sp.amount_vnd, 200_000);
        assert_eq!(n_sp.phone.as_deref(), Some("0988777666"));

        let ip = build_sample_vendor_webhook("IPOS", false, "IPOS-77", 120_000, "0909111222", "Hai");
        let n_ip = normalize_vendor_webhook("IPOS", &ip).expect("ipos ok");
        assert_eq!(n_ip.external_order_id, "IPOS-77");
        assert_eq!(n_ip.amount_vnd, 120_000);
    }
}
