use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::common::i18n::t;
use crate::common::validation::{FieldError, ValidateRequest};

#[derive(Debug, Deserialize)]
pub struct CreateWorkflowRequest {
    pub code: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub template_code: Option<String>,
    pub trigger_type: Option<String>,
    pub execution_priority: Option<i32>,
    pub stacking_mode: Option<String>,
    pub exclusivity_group: Option<String>,
    pub re_entry_policy: Option<String>,
    pub cooldown_days: Option<i32>,
    pub definition: Option<Value>,
}

impl ValidateRequest for CreateWorkflowRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.name = self.name.trim().to_string();
        if self.name.is_empty() {
            return Err(vec![FieldError::new("name", t("val.workflow.name_required"))]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct SaveWorkflowDraftRequest {
    pub name: String,
    pub description: Option<String>,
    pub execution_priority: Option<i32>,
    pub stacking_mode: Option<String>,
    pub exclusivity_group: Option<String>,
    pub re_entry_policy: Option<String>,
    pub cooldown_days: Option<i32>,
    pub definition: Value,
}

impl ValidateRequest for SaveWorkflowDraftRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.name = self.name.trim().to_string();
        if self.name.is_empty() {
            return Err(vec![FieldError::new("name", t("val.workflow.name_required"))]);
        }
        if !self.definition.is_object() {
            return Err(vec![FieldError::new(
                "definition",
                t("val.workflow.invalid_definition"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct ToggleWorkflowStatusRequest {
    pub status: String,
}

impl ValidateRequest for ToggleWorkflowStatusRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.status = self.status.trim().to_ascii_uppercase();
        if !matches!(self.status.as_str(), "ACTIVE" | "PAUSED") {
            return Err(vec![FieldError::new("status", "Expected ACTIVE or PAUSED")]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct SimulateWorkflowRequest {
    pub member_id: Option<Uuid>,
    pub mock_member: Option<Value>,
    pub mock_event: Value,
    pub definition_override: Option<Value>,
}

impl ValidateRequest for SimulateWorkflowRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        if !self.mock_event.is_object() {
            return Err(vec![FieldError::new(
                "mock_event",
                t("val.workflow.invalid_definition"),
            )]);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct ExecutionsQuery {
    pub workflow_id: Option<Uuid>,
    pub status: Option<String>,
    pub limit: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct TriggerCohortRequest {
    pub limit: Option<u64>,
}

impl ValidateRequest for TriggerCohortRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct KillSwitchWorkflowRequest {
    pub reason: Option<String>,
}

impl ValidateRequest for KillSwitchWorkflowRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct OpenCustomEventRequest {
    pub event_type: String,
    pub event_id: Option<String>,
    pub member_id: Option<Uuid>,
    pub payload: Option<Value>,
}

impl ValidateRequest for OpenCustomEventRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        self.event_type = self.event_type.trim().to_string();
        if self.event_type.is_empty() {
            return Err(vec![FieldError::new(
                "event_type",
                t("val.workflow.event_type_required"),
            )]);
        }
        Ok(())
    }
}
