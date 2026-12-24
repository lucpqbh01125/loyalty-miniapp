use sea_orm::TransactionTrait;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::audit::write_audit_log;
use crate::common::error::AppError;
use crate::common::i18n::{t, ts};
use crate::common::try_catch::try_service;
use crate::constants::events::INVENTORY_UPDATED;
use crate::repositories::sku_repository;
use crate::state::AppState;

pub async fn toggle_portal_sku(
    state: &AppState,
    tenant_id: Uuid,
    actor_role: &str,
    actor_id: &str,
    sku_id: Uuid,
) -> Result<(bool, Value), AppError> {
    try_service("portal_sku_toggle_service::toggle_portal_sku", async {
        let tx = state.db.begin().await?;
        let (sku_code, name, is_active) = sku_repository::toggle_sku(&tx, sku_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound(ts("repo_sku_not_found")))?;

        write_audit_log(
            &tx,
            tenant_id,
            actor_role,
            actor_id,
            "SKU_TOGGLED",
            "SKU",
            &sku_code,
            if is_active {
                t("svc.sku.audit_enabled")
            } else {
                t("svc.sku.audit_disabled")
            },
            None,
            Some(json!({ "name": name, "is_active": is_active })),
        )
        .await?;

        tx.commit().await?;

        state.realtime.publish(
            INVENTORY_UPDATED,
            Some(tenant_id),
            None,
            json!({ "sku_id": sku_id, "is_active": is_active }),
        );

        Ok((
            is_active,
            json!({ "id": sku_id, "sku_code": sku_code, "is_active": is_active }),
        ))
    })
    .await
}
