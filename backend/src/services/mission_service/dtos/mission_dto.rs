use serde::Deserialize;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct ApplyReferralRequest {
    pub referral_code: String,
}

impl ValidateRequest for ApplyReferralRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.referral_code = self.referral_code.trim().to_uppercase();
        if self.referral_code.len() < 4 {
            return Err(vec![FieldError::new(
                "referral_code",
                t("val.mission.referral_code_invalid"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct UpsertMissionRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub mission_type: String,
    pub reward_points: i64,
    pub max_claims_per_member: Option<i32>,
    pub is_active: Option<bool>,
}

impl ValidateRequest for UpsertMissionRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.code = self.code.trim().to_uppercase();
        self.name = self.name.trim().to_string();
        self.mission_type = self.mission_type.trim().to_uppercase();
        if self.name.len() < 2 || self.reward_points <= 0 {
            return Err(vec![FieldError::new(
                "name",
                t("val.mission.name_points_required"),
            )]);
        }
        if !matches!(
            self.mission_type.as_str(),
            "DAILY_CHECKIN"
                | "COMPLETE_PROFILE"
                | "FIRST_POS_BILL"
                | "FIRST_REWARD_REDEEM"
                | "REFER_FRIEND"
                | "CUSTOM_ACTION"
        ) {
            return Err(vec![FieldError::new(
                "mission_type",
                t("val.mission.type_invalid"),
            )]);
        }
        Ok(())
    }
}
