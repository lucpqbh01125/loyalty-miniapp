use std::convert::Infallible;
use std::time::Duration;

use axum::extract::{Query, State};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use crate::common::error::AppError;
use crate::common::i18n::t;
use crate::common::middleware::AuthContext;
use crate::common::response::ApiResponse;
use crate::common::try_catch::try_controller;
use crate::common::validation::ValidatedJson;
use crate::services::tenant_service;
use crate::services::tenant_service::dtos::tenant_dto::{
    CreateTenantRequest, EventsStreamQuery, UpdateWhitelabelRequest,
};
use crate::state::AppState;

pub async fn health_check(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    try_controller("tenant_controller::health_check", async move {
        let data = tenant_service::health_check(&state).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn workspace_bootstrap(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("tenant_controller::workspace_bootstrap", async move {
        let data = tenant_service::workspace_bootstrap(&state).await?;
        Ok(ApiResponse::success(data))
    })
    .await
}

pub async fn create_tenant(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateTenantRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("tenant_controller::create_tenant", async move {
        auth.require_platform_admin()?;
        let (msg, data) = tenant_service::create_tenant(&state, payload).await?;
        Ok(ApiResponse::created(msg, data))
    })
    .await
}

pub async fn update_portal_whitelabel(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<UpdateWhitelabelRequest>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("tenant_controller::update_portal_whitelabel", async move {
        auth.require_admin()?;
        let data = tenant_service::update_portal_whitelabel(
            &state,
            auth.tenant_id(),
            auth.role(),
            &auth.claims.sub,
            payload,
        )
        .await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.tenant.whitelabel_saved"),
            data,
        ))
    })
    .await
}

pub async fn demo_reset_handler(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {
    try_controller("tenant_controller::demo_reset_handler", async move {
        let data = tenant_service::reset_demo(&state).await?;
        Ok(ApiResponse::success_with_message(
            t("ctrl.tenant.demo_reset_ok"),
            data,
        ))
    })
    .await
}

pub async fn events_stream(
    State(state): State<AppState>,
    Query(query): Query<EventsStreamQuery>,
) -> Result<Response, AppError> {
    try_controller("tenant_controller::events_stream", async move {
        let rx = state.realtime.subscribe();
        let filter_tenant = query.tenant_id;

        let stream = BroadcastStream::new(rx).filter_map(move |msg| match msg {
            Ok(event) => {
                let matches = match (filter_tenant, event.tenant_id) {
                    (Some(wanted), Some(actual)) => wanted == actual,
                    _ => true,
                };
                if !matches {
                    return None;
                }
                let payload = serde_json::to_string(&event).unwrap_or_else(|_| "{}".to_string());
                Some(Ok::<Event, Infallible>(
                    Event::default().event(event.event_type).data(payload),
                ))
            }
            Err(_) => None,
        });

        Ok(Sse::new(stream)
            .keep_alive(
                KeepAlive::new()
                    .interval(Duration::from_secs(15))
                    .text("ping"),
            )
            .into_response())
    })
    .await
}
