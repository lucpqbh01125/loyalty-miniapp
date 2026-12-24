use sea_orm::{DatabaseConnection, DatabaseTransaction, TransactionTrait};
use serde_json::json;

use crate::common::auth::sha256_hex;
use crate::common::error::AppError;
use crate::repositories::{pos_connector_repository, seed_repository};

pub async fn seed_if_empty(db: &DatabaseConnection) -> Result<(), AppError> {
    let count = seed_repository::count_tenants(db).await?;
    if count > 0 {
        tracing::info!(
            tenants = count,
            "Database already initialized, skipping initial clean workspace seed"
        );
        return Ok(());
    }

    tracing::info!("Initializing clean empty store workspace (Primera Store)...");
    let tx = db.begin().await?;
    insert_clean_default_tenant(&tx).await?;
    tx.commit().await?;
    tracing::info!("Clean store workspace initialized successfully");
    Ok(())
}

pub async fn reset_demo_data(db: &DatabaseConnection) -> Result<(), AppError> {
    let tx = db.begin().await?;
    seed_repository::reset_all_tenants_tx(&tx).await?;
    insert_clean_default_tenant(&tx).await?;
    tx.commit().await?;
    Ok(())
}

async fn insert_clean_default_tenant(tx: &DatabaseTransaction) -> Result<(), AppError> {
    let whitelabel = json!({
        "brand_name": "Primera Store",
        "tagline": "Tích điểm thành viên & đổi ưu đãi tại cửa hàng",
        "primary_color": "#FA9300",
        "gradient": "linear-gradient(135deg, #FA9300 0%, #D98000 100%)",
        "soft_bg": "#FFF8ED",
        "logo_text": "PR",
        "home_blocks": [
            { "key": "hero_card", "label": "Thẻ Hội Viên Số", "enabled": true, "order": 1 },
            { "key": "quick_actions", "label": "Phím Tắt QR & Đổi Quà", "enabled": true, "order": 2 },
            { "key": "featured_rewards", "label": "Quà Dành Cho Bạn", "enabled": true, "order": 3 },
            { "key": "active_campaigns", "label": "Ưu Đãi Đang Diễn Ra", "enabled": true, "order": 4 }
        ]
    });

    let api_key = "pr_live_demo_key_2026";
    let tenant_id = seed_repository::insert_demo_tenant(
        tx,
        "PRIMERA",
        "Primera Store",
        "ENTERPRISE",
        &whitelabel,
        &sha256_hex(api_key),
        "pr_live_••••2026",
        api_key,
    )
    .await?;

    let main_store_id = seed_repository::insert_demo_store(
        tx,
        tenant_id,
        "PR-01",
        "Chi nhánh trung tâm",
        "Công viên Hòa Bình, Đường Phạm Văn Đồng, Xuân Đỉnh, Bắc Từ Liêm, Hà Nội",
    )
    .await?;

    seed_repository::insert_clean_staff_and_rule_tx(tx, tenant_id, main_store_id).await?;
    pos_connector_repository::seed_default_connectors_tx(
        tx,
        tenant_id,
        "PRIMERA",
        "Primera Store",
        Some(main_store_id),
    )
    .await?;
    Ok(())
}
