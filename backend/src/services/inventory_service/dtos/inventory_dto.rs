use serde::Deserialize;
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct CreateStockInRequest {
    pub store_id: Option<Uuid>,
    pub supplier_id: Uuid,
    pub sku_id: Uuid,
    pub quantity: i32,
    pub unit_cost_vnd: i64,
    pub note: Option<String>,
}

impl ValidateRequest for CreateStockInRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        if self.quantity <= 0 || self.unit_cost_vnd < 0 {
            return Err(vec![FieldError::new(
                "quantity",
                t("val.inventory.stock_in_qty_cost"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct AdjustInventoryRequest {
    pub store_id: Option<Uuid>,
    pub sku_id: Uuid,
    pub new_quantity: i32,
    pub low_stock_threshold: Option<i32>,
    pub reason: String,
}

impl ValidateRequest for AdjustInventoryRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.reason = self.reason.trim().to_string();
        if self.new_quantity < 0 {
            return Err(vec![FieldError::new(
                "new_quantity",
                t("val.inventory.counted_qty_non_negative"),
            )]);
        }
        if self.reason.len() < 3 {
            return Err(vec![FieldError::new(
                "reason",
                t("val.inventory.adjust_reason_min"),
            )]);
        }
        Ok(())
    }
}
