use serde::Deserialize;
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct CatalogQuery {
    pub store_id: Option<Uuid>,
    pub q: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSkuRequest {
    pub sku_code: String,
    pub barcode: Option<String>,
    pub name: String,
    pub category: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub sale_price_vnd: i64,
    pub cost_price_vnd: Option<i64>,
    pub unit: Option<String>,
    pub initial_quantity: Option<i32>,
    pub store_id: Option<Uuid>,
}

impl ValidateRequest for CreateSkuRequest {}

#[derive(Debug, Deserialize)]
pub struct UpsertPortalSkuRequest {
    pub sku_code: Option<String>,
    pub barcode: Option<String>,
    pub name: String,
    pub category: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub sale_price_vnd: i64,
    pub cost_price_vnd: Option<i64>,
    pub unit: Option<String>,
    pub bonus_points: Option<i32>,
    pub low_stock_threshold: Option<i32>,
    pub initial_quantity: Option<i32>,
    pub is_active: Option<bool>,
    pub store_id: Option<Uuid>,
}

impl ValidateRequest for UpsertPortalSkuRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.name = self.name.trim().to_string();
        self.category = self.category.trim().to_string();
        if self.name.len() < 2 || self.category.is_empty() {
            return Err(vec![FieldError::new(
                "name",
                t("val.sku.name_category_required"),
            )]);
        }
        Ok(())
    }
}
