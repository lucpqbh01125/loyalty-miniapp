use serde::Deserialize;
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};
use crate::constants::roles::{ROLE_MERCHANT_ADMIN, ROLE_STAFF_POS};

#[derive(Debug, Deserialize)]
pub struct UpsertStaffRequest {
    pub username: String,
    pub full_name: String,
    pub role: String,
    pub store_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

impl ValidateRequest for UpsertStaffRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.username = self.username.trim().to_lowercase();
        self.full_name = self.full_name.trim().to_string();
        self.role = self.role.trim().to_uppercase();
        if self.full_name.len() < 2 {
            return Err(vec![FieldError::new(
                "full_name",
                t("val.staff.full_name_min"),
            )]);
        }
        if !matches!(self.role.as_str(), ROLE_STAFF_POS | ROLE_MERCHANT_ADMIN) {
            return Err(vec![FieldError::new(
                "role",
                t("val.staff.role_invalid"),
            )]);
        }
        Ok(())
    }
}
