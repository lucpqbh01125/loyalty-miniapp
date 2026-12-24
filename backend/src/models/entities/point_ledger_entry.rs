use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "point_ledger_entries")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub member_id: Uuid,
    pub entry_type: String,
    pub points_delta: i64,
    pub locked_delta: i64,
    pub balance_after: i64,
    pub locked_after: i64,
    pub ref_type: String,
    pub ref_id: String,
    pub rule_version: Option<i32>,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub calculation_trace: Option<Json>,
    pub idempotency_key: Option<String>,
    pub reason: String,
    pub actor_role: String,
    pub actor_id: String,
    pub expires_at: Option<DateTimeUtc>,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::member::Entity",
        from = "Column::MemberId",
        to = "super::member::Column::Id"
    )]
    Member,
}

impl Related<super::member::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Member.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
