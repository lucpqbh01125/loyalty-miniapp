use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct ReserveRedemptionRequest {
    pub reward_id: Uuid,
}

impl ValidateRequest for ReserveRedemptionRequest {}

#[derive(Debug, Serialize)]
pub struct ReservedRedemptionOutput {
    pub redemption_id: Uuid,
    pub one_time_code: String,
    pub reward_id: Uuid,
    pub reward_name: String,
    pub reward_type: String,
    pub discount_vnd: i64,
    pub points_locked: i64,
    pub available_points_after: i64,
    pub locked_points_after: i64,
    pub status: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct ConfirmRedemptionRequest {
    pub one_time_code: String,
}

impl ValidateRequest for ConfirmRedemptionRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.one_time_code = self.one_time_code.trim().to_uppercase();
        if self.one_time_code.is_empty() {
            return Err(vec![FieldError::new(
                "one_time_code",
                t("val.redemption.code_required"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct ConfirmedRedemptionOutput {
    pub redemption_id: Uuid,
    pub one_time_code: String,
    pub member_id: Uuid,
    pub member_name: String,
    pub reward_name: String,
    pub reward_type: String,
    pub discount_vnd: i64,
    pub points_committed: i64,
    pub status: String,
    pub confirmed_at: DateTime<Utc>,
}
