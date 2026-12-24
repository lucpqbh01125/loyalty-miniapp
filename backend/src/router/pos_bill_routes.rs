use axum::routing::{get, post};
use axum::Router;

use crate::controllers::pos_bill_controller;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/app/bills/claim",
            post(pos_bill_controller::app_claim_bill_points),
        )
        .route(
            "/api/v1/pos/bills/preview-points",
            post(pos_bill_controller::preview_bill_points),
        )
        .route(
            "/api/v1/pos/bills/claim",
            post(pos_bill_controller::pos_claim_bill_for_member),
        )
        .route(
            "/api/v1/pos/bills",
            get(pos_bill_controller::get_pos_bills).post(pos_bill_controller::create_pos_bill),
        )
        .route(
            "/api/v1/pos/bills/{id}/refund",
            post(pos_bill_controller::refund_pos_bill),
        )
}
