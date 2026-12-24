use axum::routing::{get, post, put};
use axum::Router;

use crate::controllers::{store_controller, tenant_controller};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/health", get(tenant_controller::health_check))
        .route(
            "/api/v1/workspace/bootstrap",
            get(tenant_controller::workspace_bootstrap),
        )
        .route("/api/v1/tenants", post(tenant_controller::create_tenant))
        .route(
            "/api/v1/demo/reset",
            post(tenant_controller::demo_reset_handler),
        )
        .route(
            "/api/v1/events/stream",
            get(tenant_controller::events_stream),
        )
        .route(
            "/api/v1/portal/stores",
            get(store_controller::get_portal_stores).post(store_controller::create_portal_store),
        )
        .route(
            "/api/v1/portal/stores/{id}",
            put(store_controller::update_portal_store),
        )
        .route(
            "/api/v1/portal/whitelabel",
            put(tenant_controller::update_portal_whitelabel),
        )
}
