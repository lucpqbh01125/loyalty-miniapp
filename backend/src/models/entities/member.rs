use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "members")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub member_code: String,
    pub zalo_user_id: Option<String>,
    pub zalo_name: Option<String>,
    pub avatar_url: Option<String>,
    pub phone: Option<String>,
    pub full_name: String,
    pub tier: String,
    pub available_points: i64,
    pub locked_points: i64,
    pub lifetime_points: i64,
    pub total_spent_vnd: i64,
    pub consent_accepted_at: Option<DateTimeUtc>,
    pub merged_into_member_id: Option<Uuid>,
    pub referred_by_member_id: Option<Uuid>,
    pub is_active: bool,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::point_ledger_entry::Entity")]
    PointLedgerEntry,
    #[sea_orm(has_many = "super::redemption::Entity")]
    Redemption,
    #[sea_orm(has_many = "super::pos_bill::Entity")]
    PosBill,
}

impl Related<super::point_ledger_entry::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PointLedgerEntry.def()
    }
}

impl Related<super::redemption::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Redemption.def()
    }
}

impl Related<super::pos_bill::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PosBill.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
