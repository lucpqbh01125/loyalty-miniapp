use serde::Deserialize;

use crate::common::validation::ValidateRequest;

#[derive(Debug, Deserialize)]
pub struct CreateSupplierRequest {
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
}

impl ValidateRequest for CreateSupplierRequest {}
