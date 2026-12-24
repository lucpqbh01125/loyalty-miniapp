use chrono::{DateTime, Utc};
use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct StaffUserView {
    pub id: Uuid,
    pub store_id: Option<Uuid>,
    pub store_code: Option<String>,
    pub store_name: Option<String>,
    pub username: String,
    pub full_name: String,
    pub role: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}
