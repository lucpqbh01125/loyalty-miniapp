use axum::routing::{get, post};
use axum::Router;

use crate::controllers::{audit_log_controller, open_api_controller};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/portal/audit-logs",
            get(audit_log_controller::get_portal_audit_logs),
        )
        .route(
            "/api/open/v1/members",
            post(open_api_controller::open_create_member),
        )
        .route(
            "/api/open/v1/balance",
            get(open_api_controller::open_get_balance),
        )
        .route(
            "/api/open/v1/transactions",
            post(open_api_controller::open_create_transaction),
        )
        .route(
            "/api/open/v1/refund",
            post(open_api_controller::open_refund_transaction),
        )
        .route(
            "/api/open/v1/rewards",
            get(open_api_controller::open_get_rewards),
        )
        .route(
            "/api/open/v1/redemptions",
            post(open_api_controller::open_reserve_redemption),
        )
        .route(
            "/api/open/v1/confirm",
            post(open_api_controller::open_confirm_redemption),
        )
}
