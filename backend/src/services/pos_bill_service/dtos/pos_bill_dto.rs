use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillItemInput {
    pub sku_id: Uuid,
    pub quantity: i32,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize)]
pub struct PreviewBillPointsRequest {
    pub items: Vec<BillItemInput>,
    #[serde(default)]
    pub manual_discount_vnd: i64,
    pub member_id: Option<Uuid>,
    pub voucher_code: Option<String>,
}

impl ValidateRequest for PreviewBillPointsRequest {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBillRequest {
    pub store_id: Option<Uuid>,
    pub items: Vec<BillItemInput>,
    #[serde(default)]
    pub manual_discount_vnd: i64,
    pub payment_method: Option<String>,
    pub member_id: Option<Uuid>,
    pub voucher_code: Option<String>,
    pub note: Option<String>,
    pub cash_received_vnd: Option<i64>,
}

impl ValidateRequest for CreateBillRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        if self.items.is_empty() {
            return Err(vec![FieldError::new(
                "items",
                t("val.pos_bill.items_required"),
            )]);
        }
        if self.items.iter().any(|i| i.quantity <= 0) {
            return Err(vec![FieldError::new("items", t("val.pos_bill.item_qty_positive"))]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct RefundBillRequest {
    pub reason: String,
}

impl ValidateRequest for RefundBillRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.reason = self.reason.trim().to_string();
        if self.reason.len() < 3 {
            return Err(vec![FieldError::new(
                "reason",
                t("val.pos_bill.refund_reason_required"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct AppClaimBillRequest {
    pub claim_code: String,
}

impl ValidateRequest for AppClaimBillRequest {}

#[derive(Debug, Deserialize)]
pub struct PosClaimBillRequest {
    pub claim_code: String,
    pub member_id: Uuid,
}

impl ValidateRequest for PosClaimBillRequest {}
