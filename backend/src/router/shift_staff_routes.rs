use axum::routing::{get, patch, post, put};
use axum::Router;

use crate::controllers::{shift_controller, staff_controller};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/pos/shifts/current",
            get(shift_controller::get_current_pos_shift),
        )
        .route(
            "/api/v1/pos/shifts/open",
            post(shift_controller::open_pos_shift),
        )
        .route(
            "/api/v1/pos/shifts/{id}/close",
            post(shift_controller::close_pos_shift),
        )
        .route("/api/v1/pos/shifts", get(shift_controller::get_pos_shifts))
        .route(
            "/api/v1/portal/staff",
            get(staff_controller::get_portal_staff).post(staff_controller::create_portal_staff),
        )
        .route(
            "/api/v1/portal/staff/{id}",
            put(staff_controller::update_portal_staff),
        )
        .route(
            "/api/v1/portal/staff/{id}/toggle",
            patch(staff_controller::toggle_portal_staff),
        )
}
