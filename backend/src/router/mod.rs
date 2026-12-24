pub mod auth_routes;
pub mod campaign_routes;
pub mod inventory_routes;
pub mod loyalty_routes;
pub mod member_routes;
pub mod mission_routes;
pub mod open_api_routes;
pub mod order_routes;
pub mod platform_routes;
pub mod pos_bill_routes;
pub mod reward_routes;
pub mod shift_staff_routes;
pub mod tenant_routes;
pub mod workflow_routes;

use std::time::Duration;

use axum::http::{HeaderName, HeaderValue, Method};
use axum::{middleware, Router};
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::common::request_id::request_id_middleware;
use crate::constants::headers::{
    ACCEPT_LANGUAGE, IDEMPOTENCY_KEY, X_API_KEY, X_REQUEST_ID, X_TENANT_ID,
};
use crate::state::AppState;

fn build_cors_layer(state: &AppState) -> CorsLayer {
    let base = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::AUTHORIZATION,
            axum::http::header::CONTENT_TYPE,
            axum::http::header::ACCEPT,
            HeaderName::from_static(ACCEPT_LANGUAGE),
            HeaderName::from_static(X_TENANT_ID),
            HeaderName::from_static(X_API_KEY),
            HeaderName::from_static(IDEMPOTENCY_KEY),
            HeaderName::from_static(X_REQUEST_ID),
        ])
        .expose_headers([
            axum::http::header::CONTENT_TYPE,
            HeaderName::from_static(X_REQUEST_ID),
        ])
        .max_age(Duration::from_secs(3600));

    let raw_origin = state.config.frontend_origin.trim();
    if state.config.demo_mode || raw_origin.is_empty() || raw_origin == "*" {
        return base.allow_origin(Any);
    }

    let origins: Vec<HeaderValue> = raw_origin
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|s| HeaderValue::from_str(s).ok())
        .collect();

    if origins.is_empty() {
        base.allow_origin(Any)
    } else {
        base.allow_origin(AllowOrigin::list(origins))
    }
}

pub fn build_router(state: AppState) -> Router {
    let cors = build_cors_layer(&state);

    Router::new()
        .merge(tenant_routes::routes())
        .merge(auth_routes::routes())
        .merge(member_routes::routes())
        .merge(loyalty_routes::routes())
        .merge(reward_routes::routes())
        .merge(campaign_routes::routes())
        .merge(mission_routes::routes())
        .merge(pos_bill_routes::routes())
        .merge(inventory_routes::routes())
        .merge(shift_staff_routes::routes())
        .merge(open_api_routes::routes())
        .merge(order_routes::routes())
        .merge(platform_routes::routes())
        .merge(workflow_routes::routes())
        .layer(middleware::from_fn(request_id_middleware))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
