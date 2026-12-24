use sea_orm::FromQueryResult;
use serde::Serialize;
use uuid::Uuid;

use crate::models::entities::store;

#[derive(Debug, FromQueryResult, Serialize)]
pub struct StoreRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub code: String,
    pub name: String,
    pub address: String,
    pub is_active: bool,
}

impl From<store::Model> for StoreRow {
    fn from(m: store::Model) -> Self {
        Self {
            id: m.id,
            tenant_id: m.tenant_id,
            code: m.code,
            name: m.name,
            address: m.address,
            is_active: m.is_active,
        }
    }
}

#[derive(Debug, FromQueryResult, Serialize)]
pub struct StorePublicRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub address: String,
}

impl From<store::Model> for StorePublicRow {
    fn from(m: store::Model) -> Self {
        Self {
            id: m.id,
            code: m.code,
            name: m.name,
            address: m.address,
        }
    }
}
