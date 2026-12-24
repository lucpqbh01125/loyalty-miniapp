use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use sea_orm::{DatabaseTransaction, Set};
use serde_json::json;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::domain::ledger::{ENTRY_EARN_BILL, ENTRY_WELCOME_BONUS};
use crate::models::entities::prelude::{Member, PointLedgerEntry, PosBill, PosBillItem};
use crate::models::entities::{member, point_ledger_entry, pos_bill, pos_bill_item};
use crate::repositories::base_repository::BaseRepository;

#[allow(clippy::too_many_arguments)]
pub async fn insert_demo_member_with_ledger_tx(
    tx: &DatabaseTransaction,
    tenant_id: Uuid,
    member_prefix: &str,
    idx: usize,
    m_code: &str,
    full_name: &str,
    phone: &str,
    tier: &str,
    avail: i64,
    lifetime: i64,
    spent: i64,
    now: DateTime<Utc>,
) -> Result<Uuid, AppError> {
    let created = BaseRepository::<Member>::create(
        tx,
        member::ActiveModel {
            tenant_id: Set(tenant_id),
            member_code: Set(m_code.to_owned()),
            full_name: Set(full_name.to_owned()),
            phone: Set(Some(phone.to_owned())),
            tier: Set(tier.to_owned()),
            available_points: Set(avail),
            locked_points: Set(0),
            lifetime_points: Set(lifetime),
            total_spent_vnd: Set(spent),
            consent_accepted_at: Set(Some(now - Duration::days(30 - idx as i64 * 5))),
            ..Default::default()
        },
    )
    .await?;
    let mid = created.id;

    let welcome = 100_i64;
    let remainder = avail - welcome;
    let t1 = now - Duration::days(20 - idx as i64 * 2);
    let t2 = now - Duration::days(3 - idx as i64);

    BaseRepository::<PointLedgerEntry>::create(
        tx,
        point_ledger_entry::ActiveModel {
            tenant_id: Set(tenant_id),
            member_id: Set(mid),
            entry_type: Set(ENTRY_WELCOME_BONUS.to_owned()),
            points_delta: Set(welcome),
            locked_delta: Set(0),
            balance_after: Set(welcome),
            locked_after: Set(0),
            ref_type: Set("CAMPAIGN".to_owned()),
            ref_id: Set("WELCOME_100".to_owned()),
            rule_version: Set(Some(1)),
            reason: Set("Thưởng chào mừng hội viên mới".to_owned()),
            actor_role: Set("SYSTEM".to_owned()),
            actor_id: Set("WELCOME_100".to_owned()),
            expires_at: Set(Some(now + Duration::days(300))),
            created_at: Set(t1),
            ..Default::default()
        },
    )
    .await?;

    if remainder > 0 {
        BaseRepository::<PointLedgerEntry>::create(
            tx,
            point_ledger_entry::ActiveModel {
                tenant_id: Set(tenant_id),
                member_id: Set(mid),
                entry_type: Set(ENTRY_EARN_BILL.to_owned()),
                points_delta: Set(remainder),
                locked_delta: Set(0),
                balance_after: Set(avail),
                locked_after: Set(0),
                ref_type: Set("POS_BILL".to_owned()),
                ref_id: Set(format!("BILL-{member_prefix}-00{}", idx + 1)),
                rule_version: Set(Some(1)),
                calculation_trace: Set(Some(json!({ "seeded": true, "multiplier": Decimal::ONE }))),
                reason: Set("Tích điểm giao dịch mua hàng".to_owned()),
                actor_role: Set("STAFF_POS".to_owned()),
                actor_id: Set("cashier01".to_owned()),
                expires_at: Set(Some(now + Duration::days(45))),
                created_at: Set(t2),
                ..Default::default()
            },
        )
        .await?;
    }

    Ok(mid)
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_demo_sample_bill_tx(
    tx: &DatabaseTransaction,
    tenant_id: Uuid,
    main_store_id: Uuid,
    member_prefix: &str,
    member_id: Uuid,
    sku_id: Uuid,
    sku_name: &str,
    sku_price: i64,
    now: DateTime<Utc>,
) -> Result<(), AppError> {
    let qty = 2;
    let subtotal = sku_price * i64::from(qty);
    let bill = BaseRepository::<PosBill>::create(
        tx,
        pos_bill::ActiveModel {
            tenant_id: Set(tenant_id),
            store_id: Set(main_store_id),
            bill_number: Set(format!("BILL-{member_prefix}-101")),
            member_id: Set(Some(member_id)),
            subtotal_vnd: Set(subtotal),
            discount_vnd: Set(0),
            total_vnd: Set(subtotal),
            payment_method: Set("QR_TRANSFER".to_owned()),
            points_earned: Set(24),
            status: Set("COMPLETED".to_owned()),
            created_at: Set(now - Duration::hours(5)),
            ..Default::default()
        },
    )
    .await?;

    BaseRepository::<PosBillItem>::create(
        tx,
        pos_bill_item::ActiveModel {
            bill_id: Set(bill.id),
            sku_id: Set(Some(sku_id)),
            sku_name: Set(sku_name.to_owned()),
            quantity: Set(qty),
            unit_price_vnd: Set(sku_price),
            line_total_vnd: Set(subtotal),
            ..Default::default()
        },
    )
    .await?;

    Ok(())
}
