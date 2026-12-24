use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "skus")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub sku_code: String,
    pub barcode: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub image_url: String,
    pub sale_price_vnd: i64,
    pub cost_price_vnd: i64,
    pub unit: String,
    pub bonus_points: i32,
    pub is_active: bool,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::store_inventory::Entity")]
    StoreInventory,
    #[sea_orm(has_many = "super::stock_in_receipt::Entity")]
    StockInReceipt,
    #[sea_orm(has_many = "super::pos_bill_item::Entity")]
    PosBillItem,
}

impl Related<super::store_inventory::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::StoreInventory.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
