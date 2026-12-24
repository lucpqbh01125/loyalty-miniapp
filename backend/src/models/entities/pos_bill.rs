use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "pos_bills")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub store_id: Uuid,
    pub bill_number: String,
    pub member_id: Option<Uuid>,
    pub subtotal_vnd: i64,
    pub discount_vnd: i64,
    pub total_vnd: i64,
    pub payment_method: String,
    pub points_earned: i64,
    pub redemption_id: Option<Uuid>,
    pub status: String,
    pub refund_reason: Option<String>,
    pub refunded_at: Option<DateTimeUtc>,
    pub note: String,
    pub cash_received_vnd: Option<i64>,
    pub change_due_vnd: Option<i64>,
    pub claim_code: Option<String>,
    pub claimable_points: i64,
    pub claim_expires_at: Option<DateTimeUtc>,
    pub claimed_at: Option<DateTimeUtc>,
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
    #[sea_orm(
        belongs_to = "super::store::Entity",
        from = "Column::StoreId",
        to = "super::store::Column::Id"
    )]
    Store,
    #[sea_orm(has_many = "super::pos_bill_item::Entity")]
    PosBillItem,
}

impl Related<super::member::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Member.def()
    }
}

impl Related<super::store::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Store.def()
    }
}

impl Related<super::pos_bill_item::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PosBillItem.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
