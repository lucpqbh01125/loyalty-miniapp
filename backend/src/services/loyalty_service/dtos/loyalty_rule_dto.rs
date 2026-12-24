use serde::Deserialize;
use serde_json::Value;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct UpdateRuleRequest {
    pub vnd_per_point: i64,
    pub tier_multipliers: Value,
    pub tier_thresholds: Option<Value>,
    pub rounding_mode: String,
    pub max_points_per_bill: Option<i64>,
    pub point_expiry_days: i32,
}

impl ValidateRequest for UpdateRuleRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        if self.vnd_per_point < 1000 {
            return Err(vec![FieldError::new(
                "vnd_per_point",
                t("val.rule.earn_rate_min"),
            )]);
        }
        if self.point_expiry_days < 7 {
            return Err(vec![FieldError::new(
                "point_expiry_days",
                t("val.rule.expiry_days_min"),
            )]);
        }
        Ok(())
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct SimulateRuleRequest {
    pub amount_vnd: i64,
    pub tier: String,
    #[serde(default = "default_true")]
    pub apply_active_campaigns: bool,
    pub override_vnd_per_point: Option<i64>,
    pub override_tier_multipliers: Option<Value>,
    pub override_rounding_mode: Option<String>,
    pub override_max_points_per_bill: Option<i64>,
}

impl ValidateRequest for SimulateRuleRequest {}
