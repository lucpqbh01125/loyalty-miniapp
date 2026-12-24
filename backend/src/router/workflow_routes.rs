use axum::routing::{get, patch, post, put};
use axum::Router;

use crate::controllers::{platform_workflow_controller, workflow_controller};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/portal/workflow-templates",
            get(workflow_controller::list_templates),
        )
        .route(
            "/api/v1/portal/workflows",
            get(workflow_controller::list_workflows).post(workflow_controller::create_workflow),
        )
        .route(
            "/api/v1/portal/workflows/{id}",
            get(workflow_controller::get_workflow),
        )
        .route(
            "/api/v1/portal/workflows/{id}/draft",
            put(workflow_controller::save_draft),
        )
        .route(
            "/api/v1/portal/workflows/{id}/validate",
            post(workflow_controller::validate_workflow),
        )
        .route(
            "/api/v1/portal/workflows/{id}/simulate",
            post(workflow_controller::simulate_workflow),
        )
        .route(
            "/api/v1/portal/workflows/{id}/publish",
            post(workflow_controller::publish_workflow),
        )
        .route(
            "/api/v1/portal/workflows/{id}/status",
            patch(workflow_controller::toggle_status),
        )
        .route(
            "/api/v1/portal/workflows/{id}/rollback/{version}",
            post(workflow_controller::rollback_version),
        )
        .route(
            "/api/v1/portal/workflows/{id}/trigger-cohort",
            post(workflow_controller::trigger_cohort),
        )
        .route(
            "/api/v1/portal/workflow-executions",
            get(workflow_controller::list_executions),
        )
        .route(
            "/api/v1/portal/workflow-executions/{exec_id}",
            get(workflow_controller::get_execution),
        )
        .route(
            "/api/v1/portal/workflow-executions/{exec_id}/retry",
            post(workflow_controller::retry_execution),
        )
        .route(
            "/api/v1/platform/workflows/health",
            get(platform_workflow_controller::get_platform_workflows_health),
        )
        .route(
            "/api/v1/platform/workflows/{id}/kill-switch",
            post(platform_workflow_controller::kill_switch_workflow),
        )
        .route(
            "/api/open/v1/events",
            post(platform_workflow_controller::ingest_open_event),
        )
}
