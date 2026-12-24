use serde::Deserialize;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct AppRewardsQuery {
    pub filter: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpsertRewardRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub reward_type: String,
    pub discount_vnd: Option<i64>,
    pub points_cost: i64,
    pub min_tier: Option<String>,
    pub stock_total: i32,
    pub is_active: Option<bool>,
}

impl ValidateRequest for UpsertRewardRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.code = self.code.trim().to_uppercase();
        self.name = self.name.trim().to_string();
        self.reward_type = self.reward_type.trim().to_uppercase();
        if !matches!(self.reward_type.as_str(), "VOUCHER" | "GIFT") {
            return Err(vec![FieldError::new(
                "reward_type",
                t("val.reward.type_invalid"),
            )]);
        }
        if self.points_cost <= 0 || self.stock_total < 0 {
            return Err(vec![FieldError::new(
                "points_cost",
                t("val.reward.points_stock_invalid"),
            )]);
        }
        Ok(())
    }
}
