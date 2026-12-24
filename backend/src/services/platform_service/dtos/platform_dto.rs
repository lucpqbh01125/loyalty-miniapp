use serde::Deserialize;
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};
use crate::constants::plans::{PLAN_BASIC, PLAN_BUSINESS, PLAN_ENTERPRISE};
use crate::constants::pos_vendors::is_valid_pos_vendor;

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct PlatformCreateTenantRequest {
    pub code: String,
    pub name: String,
    pub saas_plan: String,
    pub primary_color: Option<String>,
    pub tagline: Option<String>,
    pub max_stores_override: Option<i32>,
    #[serde(default = "default_true")]
    pub open_api_enabled: bool,
    #[serde(default)]
    pub contact_email: String,
    #[serde(default)]
    pub contract_note: String,
    pub expires_days: Option<i64>,
}

impl ValidateRequest for PlatformCreateTenantRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.code = self.code.trim().to_uppercase().replace(' ', "_");
        self.name = self.name.trim().to_string();
        self.saas_plan = self.saas_plan.trim().to_uppercase();
        self.contact_email = self.contact_email.trim().to_string();
        self.contract_note = self.contract_note.trim().to_string();
        let mut errs = Vec::new();
        if self.code.len() < 2 || self.name.len() < 2 {
            errs.push(FieldError::new("code", t("val.platform.code_name_min")));
        }
        if !matches!(
            self.saas_plan.as_str(),
            PLAN_BASIC | PLAN_BUSINESS | PLAN_ENTERPRISE
        ) {
            errs.push(FieldError::new("saas_plan", t("val.platform.plan_invalid")));
        }
        if let Some(max_s) = self.max_stores_override {
            if max_s <= 0 {
                errs.push(FieldError::new(
                    "max_stores_override",
                    t("val.platform.max_stores_positive"),
                ));
            }
        }
        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateTenantGovernanceRequest {
    pub name: Option<String>,
    pub saas_plan: String,
    pub max_stores_override: Option<i32>,
    #[serde(default)]
    pub clear_max_stores_override: bool,
    #[serde(default = "default_true")]
    pub open_api_enabled: bool,
    #[serde(default)]
    pub contact_email: String,
    #[serde(default)]
    pub contract_note: String,
    pub expires_days: Option<i64>,
    #[serde(default)]
    pub clear_expires_at: bool,
}

impl ValidateRequest for UpdateTenantGovernanceRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.saas_plan = self.saas_plan.trim().to_uppercase();
        self.contact_email = self.contact_email.trim().to_string();
        self.contract_note = self.contract_note.trim().to_string();
        let mut errs = Vec::new();
        if !matches!(
            self.saas_plan.as_str(),
            PLAN_BASIC | PLAN_BUSINESS | PLAN_ENTERPRISE
        ) {
            errs.push(FieldError::new("saas_plan", t("val.platform.plan_invalid")));
        }
        if let Some(max_s) = self.max_stores_override {
            if max_s <= 0 {
                errs.push(FieldError::new(
                    "max_stores_override",
                    t("val.platform.max_stores_positive"),
                ));
            }
        }
        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ToggleTenantStatusRequest {
    pub is_active: bool,
    #[serde(default)]
    pub reason: String,
}

impl ValidateRequest for ToggleTenantStatusRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.reason = self.reason.trim().to_string();
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct PlatformConnectorQuery {
    pub tenant_id: Option<Uuid>,
    pub vendor: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePosConnectorRequest {
    pub tenant_id: Uuid,
    pub connector_code: String,
    pub vendor: String,
    pub display_name: String,
    pub store_id: Option<Uuid>,
    #[serde(default = "default_true")]
    pub sync_bills: bool,
    #[serde(default = "default_true")]
    pub sync_refunds: bool,
    #[serde(default = "default_true")]
    pub sync_members: bool,
}

impl ValidateRequest for CreatePosConnectorRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.connector_code = self.connector_code.trim().to_uppercase().replace(' ', "-");
        self.vendor = self.vendor.trim().to_uppercase();
        self.display_name = self.display_name.trim().to_string();
        let mut errs = Vec::new();
        if self.connector_code.len() < 2 || self.display_name.len() < 2 {
            errs.push(FieldError::new(
                "connector_code",
                t("val.platform.connector_code_name_min"),
            ));
        }
        if !is_valid_pos_vendor(&self.vendor) {
            errs.push(FieldError::new("vendor", t("val.platform.vendor_invalid")));
        }
        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdatePosConnectorRequest {
    pub display_name: String,
    pub store_id: Option<Uuid>,
    #[serde(default = "default_true")]
    pub sync_bills: bool,
    #[serde(default = "default_true")]
    pub sync_refunds: bool,
    #[serde(default = "default_true")]
    pub sync_members: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

impl ValidateRequest for UpdatePosConnectorRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.display_name = self.display_name.trim().to_string();
        if self.display_name.len() < 2 {
            return Err(vec![FieldError::new(
                "display_name",
                t("val.platform.connector_code_name_min"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct SimulatePosOrderRequest {
    pub connector_id: Uuid,
    pub member_code: Option<String>,
    pub phone: Option<String>,
    pub external_order_id: Option<String>,
    pub amount_vnd: i64,
}

impl ValidateRequest for SimulatePosOrderRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        let mut errs = Vec::new();
        if self.amount_vnd <= 0 {
            errs.push(FieldError::new(
                "amount_vnd",
                t("val.platform.amount_positive"),
            ));
        }
        let has_code = self
            .member_code
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty());
        let has_phone = self.phone.as_deref().is_some_and(|s| !s.trim().is_empty());
        if !has_code && !has_phone {
            errs.push(FieldError::new(
                "member_code",
                t("val.platform.member_ref_required"),
            ));
        }
        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct PlatformAuditQuery {
    pub tenant_id: Option<Uuid>,
    pub actor_role: Option<String>,
    pub q: Option<String>,
}
