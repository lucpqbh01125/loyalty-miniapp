use axum::routing::{get, patch, put};
use axum::Router;

use crate::controllers::{campaign_controller, dashboard_controller};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/portal/overview",
            get(dashboard_controller::get_portal_overview),
        )
        .route(
            "/api/v1/portal/campaigns",
            get(campaign_controller::get_portal_campaigns)
                .post(campaign_controller::create_portal_campaign),
        )
        .route(
            "/api/v1/portal/campaigns/{id}",
            put(campaign_controller::update_portal_campaign),
        )
        .route(
            "/api/v1/portal/campaigns/{id}/toggle",
            patch(campaign_controller::toggle_portal_campaign),
        )
}
