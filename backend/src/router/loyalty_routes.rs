use axum::routing::{get, post};
use axum::Router;

use crate::controllers::{ledger_controller, loyalty_rule_controller};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/app/ledger", get(ledger_controller::get_app_ledger))
        .route(
            "/api/v1/portal/ledger",
            get(ledger_controller::get_portal_ledger),
        )
        .route(
            "/api/v1/portal/ledger/reconcile",
            get(ledger_controller::reconcile_portal_ledger),
        )
        .route(
            "/api/v1/portal/ledger/adjust",
            post(ledger_controller::manual_adjust_points),
        )
        .route(
            "/api/v1/portal/rules",
            get(loyalty_rule_controller::get_portal_rules)
                .put(loyalty_rule_controller::update_portal_rules),
        )
        .route(
            "/api/v1/portal/rules/simulate",
            post(loyalty_rule_controller::simulate_portal_rules),
        )
}
