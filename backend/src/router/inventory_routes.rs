use axum::routing::{get, patch, post, put};
use axum::Router;

use crate::controllers::{inventory_controller, sku_controller, supplier_controller};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/pos/catalog", get(sku_controller::get_pos_catalog))
        .route(
            "/api/v1/pos/inventory/stock-in",
            get(inventory_controller::get_stock_in_receipts)
                .post(inventory_controller::create_stock_in_receipt),
        )
        .route("/api/v1/pos/skus", post(sku_controller::create_pos_sku))
        .route(
            "/api/v1/pos/suppliers",
            get(supplier_controller::get_pos_suppliers)
                .post(supplier_controller::create_pos_supplier),
        )
        .route(
            "/api/v1/portal/skus",
            get(sku_controller::get_portal_skus).post(sku_controller::create_portal_sku),
        )
        .route(
            "/api/v1/portal/skus/{id}",
            put(sku_controller::update_portal_sku),
        )
        .route(
            "/api/v1/portal/skus/{id}/toggle",
            patch(sku_controller::toggle_portal_sku),
        )
        .route(
            "/api/v1/portal/inventory/adjust",
            post(inventory_controller::adjust_portal_inventory),
        )
        .route(
            "/api/v1/portal/suppliers",
            get(supplier_controller::get_portal_suppliers)
                .post(supplier_controller::create_portal_supplier),
        )
        .route(
            "/api/v1/portal/suppliers/{id}",
            put(supplier_controller::update_portal_supplier),
        )
}
