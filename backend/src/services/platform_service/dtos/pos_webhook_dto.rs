use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::common::validation::ValidateRequest;

#[derive(Debug, Deserialize)]
pub struct WebhookApiKeyQuery {
    pub api_key: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PlatformWebhookLogsQuery {
    pub tenant_id: Option<Uuid>,
    pub vendor: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct SimulateNativeWebhookRequest {
    pub event_type: Option<String>,
    pub phone: Option<String>,
    pub customer_name: Option<String>,
    pub external_order_id: Option<String>,
    pub amount_vnd: Option<i64>,
    pub raw_payload: Option<Value>,
}

impl ValidateRequest for SimulateNativeWebhookRequest {}
