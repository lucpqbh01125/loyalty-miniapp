use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PlatformTenantSummaryRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub saas_plan: String,
    pub is_active: bool,
    pub open_api_enabled: bool,
    pub max_stores_override: Option<i32>,
    pub effective_max_stores: i64,
    pub contract_note: String,
    pub contact_email: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub api_key_preview: String,
    pub whitelabel_config: Value,
    pub stores_count: i64,
    pub active_stores_count: i64,
    pub members_count: i64,
    pub completed_bills_count: i64,
    pub revenue_vnd: i64,
    pub circulating_points: i64,
    pub pos_connectors_count: i64,
    pub synced_pos_orders: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PosConnectorView {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub tenant_code: String,
    pub tenant_name: String,
    pub connector_code: String,
    pub vendor: String,
    pub display_name: String,
    pub store_id: Option<Uuid>,
    pub store_code: Option<String>,
    pub store_name: Option<String>,
    pub webhook_secret_preview: String,
    pub sync_bills: bool,
    pub sync_refunds: bool,
    pub sync_members: bool,
    pub is_active: bool,
    pub total_synced_orders: i64,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PlatformAuditLogView {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub tenant_code: String,
    pub tenant_name: String,
    pub actor_role: String,
    pub actor_id: String,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub reason: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PlatformVendorStatRow {
    pub vendor: String,
    pub connectors_count: i64,
    pub active_count: i64,
    pub total_synced_orders: i64,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PlatformDailyPointRow {
    pub day: String,
    pub points_earned: i64,
    pub points_redeemed: i64,
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct PosWebhookLogView {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub tenant_code: String,
    pub tenant_name: String,
    pub connector_id: Option<Uuid>,
    pub connector_code: String,
    pub vendor: String,
    pub event_type: String,
    pub external_order_id: String,
    pub member_phone: Option<String>,
    pub member_code: Option<String>,
    pub amount_vnd: i64,
    pub points_delta: i64,
    pub process_status: String,
    pub error_message: String,
    pub raw_payload: Value,
    pub normalized_payload: Value,
    pub created_at: DateTime<Utc>,
}
