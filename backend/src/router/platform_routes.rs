use axum::routing::{get, patch, post, put};
use axum::Router;

use crate::controllers::{
    platform_ops_controller, platform_tenant_controller, pos_webhook_controller,
};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/platform/overview",
            get(platform_tenant_controller::get_platform_overview),
        )
        .route(
            "/api/v1/platform/tenants",
            get(platform_tenant_controller::list_platform_tenants)
                .post(platform_tenant_controller::provision_platform_tenant),
        )
        .route(
            "/api/v1/platform/tenants/{id}/governance",
            put(platform_tenant_controller::update_tenant_governance),
        )
        .route(
            "/api/v1/platform/tenants/{id}/status",
            patch(platform_tenant_controller::toggle_tenant_status),
        )
        .route(
            "/api/v1/platform/tenants/{id}/rotate-api-key",
            post(platform_tenant_controller::rotate_tenant_api_key),
        )
        .route(
            "/api/v1/platform/pos-connectors",
            get(platform_ops_controller::list_pos_connectors)
                .post(platform_ops_controller::create_pos_connector),
        )
        .route(
            "/api/v1/platform/pos-connectors/{id}",
            put(platform_ops_controller::update_pos_connector),
        )
        .route(
            "/api/v1/platform/pos-connectors/{id}/toggle",
            patch(platform_ops_controller::toggle_pos_connector),
        )
        .route(
            "/api/v1/platform/pos-connectors/simulate-order",
            post(platform_ops_controller::simulate_pos_connector_order),
        )
        .route(
            "/api/v1/platform/pos-connectors/{id}/simulate-webhook",
            post(pos_webhook_controller::simulate_native_pos_webhook),
        )
        .route(
            "/api/v1/platform/pos-webhooks",
            get(pos_webhook_controller::list_platform_webhook_logs),
        )
        .route(
            "/api/v1/portal/pos-hub",
            get(pos_webhook_controller::list_portal_pos_hub),
        )
        .route(
            "/api/open/v1/webhooks/{vendor}/{connector_code}",
            post(pos_webhook_controller::ingest_public_pos_webhook),
        )
        .route(
            "/api/v1/platform/audit-logs",
            get(platform_ops_controller::list_platform_audit_logs),
        )
        .route(
            "/api/v1/platform/ledger/reconcile",
            get(platform_ops_controller::reconcile_global_ledgers),
        )
}
