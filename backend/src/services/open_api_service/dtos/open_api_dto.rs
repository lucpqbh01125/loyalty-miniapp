use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct OpenCreateMemberRequest {
    pub full_name: String,
    pub phone: String,
    pub zalo_user_id: Option<String>,
}

impl ValidateRequest for OpenCreateMemberRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.phone = self.phone.trim().to_string();
        self.full_name = self.full_name.trim().to_string();
        if self.phone.len() < 8 || self.full_name.len() < 2 {
            return Err(vec![FieldError::new(
                "phone",
                t("val.open_api.phone_name_invalid"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct OpenBalanceQuery {
    pub member_code: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OpenTransactionRequest {
    pub member_code: Option<String>,
    pub phone: Option<String>,
    pub external_order_id: String,
    pub amount_vnd: i64,
    pub store_code: Option<String>,
    #[serde(default)]
    pub pos_vendor: Option<String>,
    #[serde(default)]
    pub connector_code: Option<String>,
    #[serde(default)]
    pub customer_name: Option<String>,
    #[serde(default)]
    pub auto_enroll: bool,
}

impl ValidateRequest for OpenTransactionRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        if self.amount_vnd <= 0 {
            return Err(vec![FieldError::new(
                "amount_vnd",
                t("val.open_api.amount_positive"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OpenRefundRequest {
    pub member_code: Option<String>,
    pub phone: Option<String>,
    pub external_order_id: String,
    pub points_to_deduct: i64,
    pub reason: Option<String>,
}

impl ValidateRequest for OpenRefundRequest {}

#[derive(Debug, Deserialize)]
pub struct OpenReserveRequest {
    pub member_code: Option<String>,
    pub phone: Option<String>,
    pub reward_id: Uuid,
}

impl ValidateRequest for OpenReserveRequest {}

#[derive(Debug, Deserialize)]
pub struct OpenConfirmRequest {
    pub one_time_code: String,
}

impl ValidateRequest for OpenConfirmRequest {}
