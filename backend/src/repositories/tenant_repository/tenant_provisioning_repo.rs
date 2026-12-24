use sea_orm::sea_query::OnConflict;
use sea_orm::{ConnectionTrait, DatabaseTransaction, EntityTrait, Set};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{LoyaltyMission, LoyaltyRule, StaffUser, Store, Tenant};
use crate::models::entities::{loyalty_mission, loyalty_rule, staff_user, store, tenant};
use crate::repositories::base_repository::BaseRepository;

#[allow(clippy::too_many_arguments)]
pub async fn provision_tenant_tx(
    tx: &DatabaseTransaction,
    code: &str,
    name: &str,
    plan: &str,
    prefix: &str,
    whitelabel: &Value,
    api_key_hash: &str,
    api_key_preview: &str,
    raw_api_key: &str,
) -> Result<(Uuid, Uuid), AppError> {
    let created_tenant = BaseRepository::<Tenant>::create(
        tx,
        tenant::ActiveModel {
            code: Set(code.to_owned()),
            name: Set(name.to_owned()),
            saas_plan: Set(plan.to_owned()),
            whitelabel_config: Set(whitelabel.clone()),
            api_key_hash: Set(api_key_hash.to_owned()),
            api_key_preview: Set(api_key_preview.to_owned()),
            demo_api_key: Set(Some(raw_api_key.to_owned())),
            ..Default::default()
        },
    )
    .await?;
    let tenant_id = created_tenant.id;

    let created_store = BaseRepository::<Store>::create(
        tx,
        store::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set(format!("{prefix}-01")),
            name: Set(format!("{name} - Chi nhánh 01")),
            address: Set("Chưa cập nhật địa chỉ".to_owned()),
            ..Default::default()
        },
    )
    .await?;
    let store_id = created_store.id;

    StaffUser::insert_many([
        staff_user::ActiveModel {
            tenant_id: Set(tenant_id),
            store_id: Set(None),
            username: Set("admin".to_owned()),
            full_name: Set("Quản Trị Viên".to_owned()),
            role: Set("MERCHANT_ADMIN".to_owned()),
            ..Default::default()
        },
        staff_user::ActiveModel {
            tenant_id: Set(tenant_id),
            store_id: Set(Some(store_id)),
            username: Set("cashier01".to_owned()),
            full_name: Set("Thu Ngân Quầy 01".to_owned()),
            role: Set("STAFF_POS".to_owned()),
            ..Default::default()
        },
    ])
    .exec(tx)
    .await?;

    BaseRepository::<LoyaltyRule>::create(
        tx,
        loyalty_rule::ActiveModel {
            tenant_id: Set(tenant_id),
            version: Set(1),
            vnd_per_point: Set(10_000),
            tier_multipliers: Set(json!({ "STANDARD": 1.0, "GOLD": 1.5, "DIAMOND": 2.0 })),
            tier_thresholds: Set(json!({ "GOLD": 1000, "DIAMOND": 3000 })),
            rounding_mode: Set("ROUND".to_owned()),
            point_expiry_days: Set(365),
            is_active: Set(true),
            ..Default::default()
        },
    )
    .await?;

    Ok((tenant_id, store_id))
}

pub async fn seed_default_missions<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
) -> Result<(), AppError> {
    let specs = [
        ("COMPLETE_PROFILE", "Hoàn thiện hồ sơ hội viên", "Cập nhật đầy đủ họ tên và số điện thoại liên hệ trên thẻ thành viên.", "COMPLETE_PROFILE", 25_i64, 1_i32),
        ("FIRST_POS_BILL", "Đơn hàng đầu tiên tại quầy", "Hoàn tất ít nhất 1 hóa đơn mua hàng tích điểm tại cửa hàng.", "FIRST_POS_BILL", 30, 1),
        ("FIRST_REWARD_REDEEM", "Trải nghiệm đổi ưu đãi", "Đổi thành công voucher hoặc quà tặng đầu tiên trong kho ưu đãi.", "FIRST_REWARD_REDEEM", 20, 1),
        ("REFER_FRIEND", "Giới thiệu bạn bè nhận thưởng", "Chia sẻ mã hội viên của bạn để nhận +40 điểm mỗi lượt giới thiệu thành công.", "REFER_FRIEND", 40, 5),
        ("ZALO_OA_FOLLOW", "Quan tâm Zalo OA thương hiệu", "Nhấn xác nhận theo dõi Zalo OA để nhận ưu đãi bí mật hàng tuần.", "CUSTOM_ACTION", 15, 1),
    ];
    let models: Vec<loyalty_mission::ActiveModel> = specs
        .into_iter()
        .map(|(c, n, d, mt, pts, max_c)| loyalty_mission::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set(c.to_owned()),
            name: Set(n.to_owned()),
            description: Set(d.to_owned()),
            mission_type: Set(mt.to_owned()),
            reward_points: Set(pts),
            max_claims_per_member: Set(max_c),
            is_active: Set(true),
            ..Default::default()
        })
        .collect();
    LoyaltyMission::insert_many(models)
        .on_conflict(
            OnConflict::columns([
                loyalty_mission::Column::TenantId,
                loyalty_mission::Column::Code,
            ])
            .do_nothing()
            .to_owned(),
        )
        .do_nothing()
        .exec(db)
        .await?;
    Ok(())
}
