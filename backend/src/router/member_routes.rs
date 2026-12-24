use axum::routing::{get, post};
use axum::Router;

use crate::controllers::{app_member_controller, portal_member_controller};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/app/home", get(app_member_controller::get_app_home))
        .route(
            "/api/v1/app/consent",
            post(app_member_controller::submit_app_consent),
        )
        .route("/api/v1/app/qr", get(app_member_controller::get_app_qr))
        .route(
            "/api/v1/pos/members/lookup",
            get(app_member_controller::pos_lookup_member),
        )
        .route(
            "/api/v1/pos/members",
            post(app_member_controller::pos_create_member),
        )
        .route(
            "/api/v1/pos/members/{id}/reserve-reward",
            post(app_member_controller::pos_assist_reserve_reward),
        )
        .route(
            "/api/v1/portal/members",
            get(portal_member_controller::get_portal_members)
                .post(portal_member_controller::portal_create_member),
        )
        .route(
            "/api/v1/portal/members/segment-bonus",
            post(portal_member_controller::grant_portal_segment_bonus),
        )
        .route(
            "/api/v1/portal/members/merge",
            post(portal_member_controller::merge_portal_members),
        )
        .route(
            "/api/v1/portal/members/{id}",
            get(portal_member_controller::get_portal_member_detail)
                .put(portal_member_controller::update_portal_member),
        )
}
