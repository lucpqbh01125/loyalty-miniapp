use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use sea_orm::sea_query::Expr;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseTransaction, DbBackend, EntityTrait, PaginatorTrait,
    QueryFilter, Set, Statement,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::{
    AuditLog, Campaign, LoyaltyRule, Sku, StaffUser, Store, Tenant,
};
use crate::models::entities::{audit_log, campaign, loyalty_rule, sku, staff_user, store, tenant};
use crate::repositories::base_repository::BaseRepository;
use crate::repositories::tenant_repository::seed_default_missions;

pub async fn count_tenants<C: ConnectionTrait>(db: &C) -> Result<i64, AppError> {
    let count = BaseRepository::<Tenant>::query().count(db).await?;
    Ok(count as i64)
}

pub async fn reset_all_tenants_tx(tx: &DatabaseTransaction) -> Result<(), AppError> {
    tx.execute(Statement::from_string(
        DbBackend::Postgres,
        "SET LOCAL primera.allow_demo_reset = 'true'",
    ))
    .await?;
    Tenant::delete_many().exec(tx).await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_demo_tenant<C: ConnectionTrait>(
    db: &C,
    code: &str,
    name: &str,
    saas_plan: &str,
    whitelabel: &Value,
    api_key_hash: &str,
    api_key_preview: &str,
    demo_api_key: &str,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<Tenant>::create(
        db,
        tenant::ActiveModel {
            code: Set(code.to_owned()),
            name: Set(name.to_owned()),
            saas_plan: Set(saas_plan.to_owned()),
            whitelabel_config: Set(whitelabel.clone()),
            api_key_hash: Set(api_key_hash.to_owned()),
            api_key_preview: Set(api_key_preview.to_owned()),
            demo_api_key: Set(Some(demo_api_key.to_owned())),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

pub async fn insert_demo_store<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    code: &str,
    name: &str,
    address: &str,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<Store>::create(
        db,
        store::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set(code.to_owned()),
            name: Set(name.to_owned()),
            address: Set(address.to_owned()),
            ..Default::default()
        },
    )
    .await?;
    Ok(created.id)
}

pub async fn insert_clean_staff_and_rule_tx(
    tx: &DatabaseTransaction,
    tenant_id: Uuid,
    main_store_id: Uuid,
) -> Result<(), AppError> {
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
            store_id: Set(Some(main_store_id)),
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
            max_points_per_bill: Set(None),
            point_expiry_days: Set(365),
            is_active: Set(true),
            ..Default::default()
        },
    )
    .await?;

    Ok(())
}

pub async fn insert_demo_staff_and_rules_tx(
    tx: &DatabaseTransaction,
    tenant_id: Uuid,
    main_store_id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), AppError> {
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
            store_id: Set(Some(main_store_id)),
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
            max_points_per_bill: Set(None),
            point_expiry_days: Set(365),
            is_active: Set(true),
            ..Default::default()
        },
    )
    .await?;

    let starts = Some(now - Duration::days(7));
    let ends = Some(now + Duration::days(60));
    Campaign::insert_many([
        campaign::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set("WELCOME_100".to_owned()),
            name: Set("Thưởng Chào Mừng Hội Viên Mới".to_owned()),
            description: Set(
                "Kích hoạt thẻ & đồng ý điều khoản nhận ngay +100 điểm thưởng".to_owned(),
            ),
            campaign_type: Set("WELCOME_BONUS".to_owned()),
            multiplier: Set(Decimal::ONE),
            bonus_points: Set(100),
            is_active: Set(true),
            starts_at: Set(starts),
            ends_at: Set(ends),
            ..Default::default()
        },
        campaign::ActiveModel {
            tenant_id: Set(tenant_id),
            code: Set("HAPPY_X2".to_owned()),
            name: Set("Ưu Đãi Nhân Đôi Điểm (×2)".to_owned()),
            description: Set(
                "Nhân 2 lần tổng điểm tích lũy cho mọi đơn hàng đủ điều kiện".to_owned(),
            ),
            campaign_type: Set("POINT_MULTIPLIER".to_owned()),
            multiplier: Set(Decimal::from(2)),
            bonus_points: Set(0),
            is_active: Set(true),
            starts_at: Set(starts),
            ends_at: Set(ends),
            ..Default::default()
        },
    ])
    .exec(tx)
    .await?;

    Ok(())
}

pub async fn insert_demo_missions_and_audit_tx(
    tx: &DatabaseTransaction,
    tenant_id: Uuid,
    tenant_code: &str,
    saas_plan: &str,
    stores_count: usize,
) -> Result<(), AppError> {
    Sku::update_many()
        .col_expr(sku::Column::BonusPoints, Expr::value(5))
        .filter(sku::Column::TenantId.eq(tenant_id))
        .filter(
            sku::Column::SkuCode
                .is_in(["CF-004", "CF-006", "GM-001", "GM-004", "GD-001", "GD-003"]),
        )
        .exec(tx)
        .await?;

    seed_default_missions(tx, tenant_id).await?;

    BaseRepository::<AuditLog>::create(
        tx,
        audit_log::ActiveModel {
            tenant_id: Set(tenant_id),
            actor_role: Set("MERCHANT_ADMIN".to_owned()),
            actor_id: Set("SYSTEM".to_owned()),
            action: Set("TENANT_INITIALIZED".to_owned()),
            entity_type: Set("TENANT".to_owned()),
            entity_id: Set(tenant_code.to_owned()),
            reason: Set("Khởi tạo dữ liệu mẫu hệ thống Primera Loyalty".to_owned()),
            after_json: Set(Some(json!({ "saas_plan": saas_plan, "stores": stores_count }))),
            ..Default::default()
        },
    )
    .await?;

    Ok(())
}
