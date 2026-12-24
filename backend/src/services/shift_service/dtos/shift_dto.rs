use serde::Deserialize;
use uuid::Uuid;

use crate::common::validation::ValidateRequest;

#[derive(Debug, Deserialize)]
pub struct ShiftStoreQuery {
    pub store_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct OpenShiftRequest {
    pub store_id: Option<Uuid>,
    #[serde(default)]
    pub opening_cash_vnd: i64,
    pub cashier_name: Option<String>,
    pub note: Option<String>,
}

impl ValidateRequest for OpenShiftRequest {}

#[derive(Debug, Deserialize)]
pub struct CloseShiftRequest {
    pub closing_cash_counted_vnd: i64,
    pub note: Option<String>,
}

impl ValidateRequest for CloseShiftRequest {}
