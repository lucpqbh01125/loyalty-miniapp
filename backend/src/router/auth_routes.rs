use axum::routing::{get, post};
use axum::Router;

use crate::controllers::auth_controller;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/demo/switch-context",
            post(auth_controller::demo_switch_context),
        )
        .route(
            "/api/v1/auth/zalo/status",
            get(auth_controller::get_zalo_status),
        )
        .route(
            "/api/v1/auth/zalo/login-url",
            get(auth_controller::get_zalo_login_url),
        )
        .route(
            "/api/v1/auth/zalo/exchange",
            post(auth_controller::exchange_zalo_auth),
        )
        .route(
            "/api/v1/auth/zalo/sandbox-login",
            post(auth_controller::zalo_sandbox_login),
        )
        .route(
            "/api/v1/auth/zalo/domain-verifier",
            post(auth_controller::set_zalo_domain_verifier),
        )
        .route(
            "/api/v1/auth/zalo/verifier-html",
            get(auth_controller::serve_zalo_domain_verifier),
        )
        .route("/api/v1/auth/me", get(auth_controller::get_auth_me))
}
