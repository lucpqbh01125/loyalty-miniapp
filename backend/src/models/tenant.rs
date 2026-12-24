use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::models::entities::{member, tenant};

#[derive(Debug, FromQueryResult, Serialize)]
pub struct TenantRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub saas_plan: String,
    pub whitelabel_config: Value,
    pub api_key_preview: String,
    pub demo_api_key: Option<String>,
    pub is_active: bool,
    pub max_stores_override: Option<i32>,
    pub open_api_enabled: bool,
    pub contract_note: String,
    pub contact_email: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<tenant::Model> for TenantRow {
    fn from(m: tenant::Model) -> Self {
        Self {
            id: m.id,
            code: m.code,
            name: m.name,
            saas_plan: m.saas_plan,
            whitelabel_config: m.whitelabel_config,
            api_key_preview: m.api_key_preview,
            demo_api_key: m.demo_api_key,
            is_active: m.is_active,
            max_stores_override: m.max_stores_override,
            open_api_enabled: m.open_api_enabled,
            contract_note: m.contract_note,
            contact_email: m.contact_email,
            expires_at: m.expires_at,
            created_at: m.created_at,
        }
    }
}

#[derive(Debug, FromQueryResult)]
pub struct TenantApiAuthRow {
    pub id: Uuid,
    pub code: String,
    pub saas_plan: String,
    pub open_api_enabled: bool,
    pub expires_at: Option<DateTime<Utc>>,
}

impl From<tenant::Model> for TenantApiAuthRow {
    fn from(m: tenant::Model) -> Self {
        Self {
            id: m.id,
            code: m.code,
            saas_plan: m.saas_plan,
            open_api_enabled: m.open_api_enabled,
            expires_at: m.expires_at,
        }
    }
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct SampleMemberRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub member_code: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub tier: String,
    pub available_points: i64,
    pub locked_points: i64,
}

impl From<member::Model> for SampleMemberRow {
    fn from(m: member::Model) -> Self {
        Self {
            id: m.id,
            tenant_id: m.tenant_id,
            member_code: m.member_code,
            full_name: m.full_name,
            phone: m.phone,
            tier: m.tier,
            available_points: m.available_points,
            locked_points: m.locked_points,
        }
    }
}
