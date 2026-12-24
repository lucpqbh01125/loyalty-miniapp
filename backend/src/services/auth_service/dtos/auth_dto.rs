use serde::Deserialize;
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};
use crate::constants::roles::{
    ROLE_CUSTOMER, ROLE_MERCHANT_ADMIN, ROLE_PLATFORM_ADMIN, ROLE_STAFF_POS,
};

#[derive(Debug, Deserialize)]
pub struct DemoSwitchRequest {
    pub tenant_id: Uuid,
    pub role: String,
    pub store_id: Option<Uuid>,
    pub member_id: Option<Uuid>,
    #[serde(default)]
    pub guest_mode: bool,
}

impl ValidateRequest for DemoSwitchRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.role = self.role.trim().to_uppercase();
        if !matches!(
            self.role.as_str(),
            ROLE_CUSTOMER | ROLE_STAFF_POS | ROLE_MERCHANT_ADMIN | ROLE_PLATFORM_ADMIN
        ) {
            return Err(vec![FieldError::new(
                "role",
                t("val.auth.role_invalid"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct ZaloLoginUrlQuery {
    pub tenant_id: Option<Uuid>,
    pub redirect_uri: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ZaloExchangeRequest {
    pub code: Option<String>,
    pub state: Option<String>,
    pub zalo_access_token: Option<String>,
    pub tenant_id: Option<Uuid>,
}

impl ValidateRequest for ZaloExchangeRequest {}

#[derive(Debug, Deserialize)]
pub struct ZaloSandboxRequest {
    pub tenant_id: Option<Uuid>,
    pub zalo_name: Option<String>,
    #[serde(default)]
    pub force_new_consent: bool,
}

impl ValidateRequest for ZaloSandboxRequest {}

#[derive(Debug, Deserialize)]
pub struct ZaloDomainVerifierRequest {
    pub code: String,
}

impl ValidateRequest for ZaloDomainVerifierRequest {}
