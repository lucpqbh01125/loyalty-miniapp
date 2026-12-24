use axum::routing::{get, patch, post, put};
use axum::Router;

use crate::controllers::order_controller;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        // Customer Miniapp endpoints
        .route("/api/v1/app/config", get(order_controller::get_app_config))
        .route(
            "/api/v1/app/stores/nearest",
            get(order_controller::get_nearest_stores),
        )
        .route("/api/v1/app/catalog", get(order_controller::get_app_catalog))
        .route(
            "/api/v1/app/orders",
            get(order_controller::list_app_orders).post(order_controller::create_app_order),
        )
        .route(
            "/api/v1/app/orders/{id}/cancel",
            post(order_controller::cancel_app_order),
        )
        // Admin Portal endpoints
        .route(
            "/api/v1/portal/app-config",
            get(order_controller::get_portal_app_config)
                .put(order_controller::update_portal_app_config),
        )
        .route(
            "/api/v1/portal/stores/locations",
            get(order_controller::list_portal_store_locations),
        )
        .route(
            "/api/v1/portal/stores/{id}/location",
            put(order_controller::update_portal_store_location),
        )
        .route(
            "/api/v1/portal/orders",
            get(order_controller::list_staff_orders),
        )
        .route(
            "/api/v1/portal/orders/{id}/status",
            patch(order_controller::update_staff_order_status),
        )
        // Mini-POS endpoints (shared staff fulfillment)
        .route(
            "/api/v1/pos/orders",
            get(order_controller::list_staff_orders),
        )
        .route(
            "/api/v1/pos/orders/{id}/status",
            patch(order_controller::update_staff_order_status),
        )
}
