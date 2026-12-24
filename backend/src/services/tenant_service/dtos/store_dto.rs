use serde::Deserialize;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct CreateStoreRequest {
    pub code: String,
    pub name: String,
    pub address: Option<String>,
}

impl ValidateRequest for CreateStoreRequest {}

#[derive(Debug, Deserialize)]
pub struct UpdateStoreRequest {
    pub code: Option<String>,
    pub name: String,
    pub address: Option<String>,
    pub is_active: Option<bool>,
}

impl ValidateRequest for UpdateStoreRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.name = self.name.trim().to_string();
        if self.name.len() < 2 {
            return Err(vec![FieldError::new(
                "name",
                t("val.store.name_min"),
            )]);
        }
        Ok(())
    }
}
