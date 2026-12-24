use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};
use crate::constants::plans::{PLAN_BASIC, PLAN_BUSINESS, PLAN_ENTERPRISE};

#[derive(Debug, Deserialize)]
pub struct CreateTenantRequest {
    pub code: String,
    pub name: String,
    pub saas_plan: String,
    pub primary_color: Option<String>,
    pub tagline: Option<String>,
}

impl ValidateRequest for CreateTenantRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.code = self.code.trim().to_uppercase().replace(' ', "_");
        self.name = self.name.trim().to_string();
        self.saas_plan = self.saas_plan.trim().to_uppercase();
        if self.code.len() < 2 || self.name.len() < 2 {
            return Err(vec![FieldError::new(
                "code",
                t("val.tenant.code_name_min"),
            )]);
        }
        if !matches!(
            self.saas_plan.as_str(),
            PLAN_BASIC | PLAN_BUSINESS | PLAN_ENTERPRISE
        ) {
            return Err(vec![FieldError::new(
                "saas_plan",
                t("val.tenant.plan_invalid"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateWhitelabelRequest {
    pub whitelabel_config: Value,
    pub saas_plan: Option<String>,
}

impl ValidateRequest for UpdateWhitelabelRequest {}

#[derive(Debug, Deserialize)]
pub struct EventsStreamQuery {
    pub tenant_id: Option<Uuid>,
}
