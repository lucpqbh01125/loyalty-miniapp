use rust_decimal::Decimal;
use serde::Deserialize;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct UpsertCampaignRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub campaign_type: String,
    pub multiplier: Option<Decimal>,
    pub bonus_points: Option<i64>,
    pub is_active: Option<bool>,
}

impl ValidateRequest for UpsertCampaignRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.code = self.code.trim().to_uppercase();
        self.name = self.name.trim().to_string();
        self.campaign_type = self.campaign_type.trim().to_uppercase();
        if !matches!(
            self.campaign_type.as_str(),
            "WELCOME_BONUS" | "POINT_MULTIPLIER" | "TARGETED_VOUCHER"
        ) {
            return Err(vec![FieldError::new(
                "campaign_type",
                t("val.campaign.type_invalid"),
            )]);
        }
        Ok(())
    }
}
