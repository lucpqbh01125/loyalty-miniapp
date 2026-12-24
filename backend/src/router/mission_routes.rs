use axum::routing::{get, patch, post, put};
use axum::Router;

use crate::controllers::mission_controller;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/app/missions",
            get(mission_controller::get_app_missions),
        )
        .route(
            "/api/v1/app/missions/check-in",
            post(mission_controller::check_in_daily),
        )
        .route(
            "/api/v1/app/missions/{code}/claim",
            post(mission_controller::claim_app_mission),
        )
        .route(
            "/api/v1/app/referrals/apply",
            post(mission_controller::apply_app_referral),
        )
        .route(
            "/api/v1/portal/missions",
            get(mission_controller::get_portal_missions)
                .post(mission_controller::create_portal_mission),
        )
        .route(
            "/api/v1/portal/missions/{id}",
            put(mission_controller::update_portal_mission),
        )
        .route(
            "/api/v1/portal/missions/{id}/toggle",
            patch(mission_controller::toggle_portal_mission),
        )
}
