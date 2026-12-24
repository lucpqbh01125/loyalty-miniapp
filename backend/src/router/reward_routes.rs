use axum::routing::{get, post, put};
use axum::Router;

use crate::controllers::{redemption_controller, reward_controller};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/app/rewards",
            get(reward_controller::get_app_rewards),
        )
        .route(
            "/api/v1/app/redemptions/reserve",
            post(redemption_controller::reserve_app_redemption),
        )
        .route(
            "/api/v1/app/wallet",
            get(redemption_controller::get_app_wallet),
        )
        .route(
            "/api/v1/app/redemptions/{id}/cancel",
            post(redemption_controller::cancel_app_redemption),
        )
        .route(
            "/api/v1/pos/redemptions/pending",
            get(redemption_controller::get_pos_pending_redemptions),
        )
        .route(
            "/api/v1/pos/redemptions/confirm",
            post(redemption_controller::confirm_pos_redemption),
        )
        .route(
            "/api/v1/portal/rewards",
            get(reward_controller::get_portal_rewards)
                .post(reward_controller::create_portal_reward),
        )
        .route(
            "/api/v1/portal/rewards/{id}",
            put(reward_controller::update_portal_reward)
                .delete(reward_controller::delete_portal_reward),
        )
}
