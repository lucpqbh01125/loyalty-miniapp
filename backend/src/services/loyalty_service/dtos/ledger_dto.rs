use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::common::pagination::PaginationParams;
use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

pub struct LedgerAppendInput<'a> {
    pub tenant_id: Uuid,
    pub member_id: Uuid,
    pub entry_type: &'a str,
    pub points_delta: i64,
    pub locked_delta: i64,
    pub lifetime_delta: i64,
    pub spent_delta_vnd: i64,
    pub ref_type: &'a str,
    pub ref_id: &'a str,
    pub rule_version: Option<i32>,
    pub calculation_trace: Option<Value>,
    pub idempotency_key: Option<&'a str>,
    pub reason: &'a str,
    pub actor_role: &'a str,
    pub actor_id: &'a str,
    pub expires_at: Option<DateTime<Utc>>,
}

pub struct LedgerAppendResult {
    pub ledger_id: Uuid,
    pub available_after: i64,
    pub locked_after: i64,
    pub tier_after: String,
}

#[derive(Debug, Deserialize)]
pub struct AppLedgerQuery {
    pub category: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PortalLedgerQuery {
    pub member_id: Option<Uuid>,
    pub entry_type: Option<String>,
    pub q: Option<String>,
    #[serde(flatten)]
    pub pagination: PaginationParams,
}

#[derive(Debug, Deserialize)]
pub struct ManualAdjustRequest {
    pub member_id: Uuid,
    pub points_delta: i64,
    pub reason: String,
}

impl ValidateRequest for ManualAdjustRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.reason = self.reason.trim().to_string();
        if self.points_delta == 0 {
            return Err(vec![FieldError::new(
                "points_delta",
                t("val.ledger.delta_non_zero"),
            )]);
        }
        if self.reason.len() < 4 {
            return Err(vec![FieldError::new(
                "reason",
                t("val.ledger.adjust_reason_min"),
            )]);
        }
        Ok(())
    }
}
