use serde::Deserialize;
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct ConsentRequest {
    pub accepted: bool,
    pub full_name: Option<String>,
    pub phone: Option<String>,
}

impl ValidateRequest for ConsentRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        if !self.accepted {
            return Err(vec![FieldError::new(
                "accepted",
                t("val.member.consent_required"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct PosMemberLookupQuery {
    pub q: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateMemberRequest {
    pub full_name: String,
    pub phone: String,
    pub tier: Option<String>,
    pub grant_welcome_bonus: Option<bool>,
}

impl ValidateRequest for CreateMemberRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.full_name = self.full_name.trim().to_string();
        self.phone = self
            .phone
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '+')
            .collect();
        if self.full_name.len() < 2 {
            return Err(vec![FieldError::new(
                "full_name",
                t("val.member.full_name_min"),
            )]);
        }
        if self.phone.len() < 8 {
            return Err(vec![FieldError::new(
                "phone",
                t("val.member.phone_invalid"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateMemberRequest {
    pub full_name: String,
    pub phone: Option<String>,
    pub tier: Option<String>,
}

impl ValidateRequest for UpdateMemberRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.full_name = self.full_name.trim().to_string();
        if self.full_name.len() < 2 {
            return Err(vec![FieldError::new(
                "full_name",
                t("val.member.full_name_min"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct SegmentBonusRequest {
    pub segment: String,
    pub bonus_points: i64,
    pub reason: String,
}

impl ValidateRequest for SegmentBonusRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.segment = self.segment.trim().to_uppercase();
        self.reason = self.reason.trim().to_string();
        if !matches!(
            self.segment.as_str(),
            "VIP" | "NEAR_UPGRADE" | "NO_CONSENT" | "NO_PURCHASE" | "ALL"
        ) {
            return Err(vec![FieldError::new(
                "segment",
                t("val.member.segment_invalid"),
            )]);
        }
        if self.bonus_points <= 0 || self.bonus_points > 50_000 {
            return Err(vec![FieldError::new(
                "bonus_points",
                t("val.member.segment_bonus_range"),
            )]);
        }
        if self.reason.len() < 4 {
            return Err(vec![FieldError::new(
                "reason",
                t("val.member.segment_reason_min"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct PosAssistReserveRequest {
    pub reward_id: Uuid,
}

impl ValidateRequest for PosAssistReserveRequest {}

#[derive(Debug, Deserialize)]
pub struct PortalMembersQuery {
    pub q: Option<String>,
    pub tier: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MergeMembersRequest {
    pub source_member_id: Uuid,
    pub target_member_id: Uuid,
    pub reason: String,
}

impl ValidateRequest for MergeMembersRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.reason = self.reason.trim().to_string();
        if self.source_member_id == self.target_member_id {
            return Err(vec![FieldError::new(
                "target_member_id",
                t("val.member.merge_same_profile"),
            )]);
        }
        if self.reason.len() < 4 {
            return Err(vec![FieldError::new(
                "reason",
                t("val.member.merge_reason_required"),
            )]);
        }
        Ok(())
    }
}
