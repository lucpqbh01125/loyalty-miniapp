use chrono::{Duration, Utc};
use serde_json::{json, Value};

use crate::common::auth::{
    sign_jwt, JwtClaims, ROLE_CUSTOMER, ROLE_PLATFORM_ADMIN, ROLE_STAFF_POS,
};
use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::repositories::zalo_auth_repository;
use crate::services::auth_service::dtos::auth_dto::DemoSwitchRequest;
use crate::state::AppState;

pub async fn demo_switch_context(
    state: &AppState,
    payload: DemoSwitchRequest,
) -> Result<Value, AppError> {
    try_service("demo_auth_service::demo_switch_context", async {
        if !state.config.demo_mode {
            return Err(AppError::Forbidden(ts("svc.auth.demo_switch_only")));
        }

        if payload.role == ROLE_PLATFORM_ADMIN {
            let claims = JwtClaims {
                sub: "platform:primera_master".to_string(),
                tenant_id: payload.tenant_id,
                role: ROLE_PLATFORM_ADMIN.to_string(),
                store_id: None,
                member_id: None,
                is_guest: false,
                exp: (Utc::now() + Duration::hours(state.config.jwt_expires_hours)).timestamp(),
            };
            let token = sign_jwt(&claims, &state.config.jwt_secret)?;
            return Ok(json!({
                "token": token,
                "role": ROLE_PLATFORM_ADMIN,
                "tenant_id": payload.tenant_id,
                "tenant_code": "PLATFORM",
                "store_id": null,
                "is_guest": false,
                "member": null
            }));
        }

        let (tenant_id, tenant_code) =
            zalo_auth_repository::find_active_tenant_by_id(&state.db, payload.tenant_id)
                .await?
                .ok_or_else(|| AppError::NotFound(ts("svc.auth.tenant_not_found")))?;

        let resolved_store_id = if let Some(sid) = payload.store_id {
            Some(sid)
        } else {
            zalo_auth_repository::find_first_active_store_id(&state.db, tenant_id).await?
        };

        let mut resolved_member = None;
        let mut is_guest = false;

        if payload.role == ROLE_CUSTOMER {
            if payload.guest_mode {
                is_guest = true;
            } else if let Some(mid) = payload.member_id {
                resolved_member =
                    zalo_auth_repository::find_member_summary_by_id(&state.db, mid, tenant_id)
                        .await?;
            } else {
                resolved_member =
                    zalo_auth_repository::find_first_member_summary(&state.db, tenant_id).await?;
            }
            if resolved_member.is_none() {
                is_guest = true;
            }
        }

        let member_id = resolved_member.as_ref().map(|m| m.id);
        let sub = match (payload.role.as_str(), member_id) {
            (ROLE_CUSTOMER, Some(mid)) => format!("member:{mid}"),
            (ROLE_CUSTOMER, None) => format!("guest:{tenant_code}"),
            (ROLE_STAFF_POS, _) => format!("staff:{tenant_code}"),
            _ => format!("admin:{tenant_code}"),
        };

        let claims = JwtClaims {
            sub,
            tenant_id,
            role: payload.role.clone(),
            store_id: resolved_store_id,
            member_id,
            is_guest,
            exp: (Utc::now() + Duration::hours(state.config.jwt_expires_hours)).timestamp(),
        };
        let token = sign_jwt(&claims, &state.config.jwt_secret)?;

        Ok(json!({
            "token": token,
            "role": payload.role,
            "tenant_id": tenant_id,
            "tenant_code": tenant_code,
            "store_id": resolved_store_id,
            "is_guest": is_guest,
            "member": resolved_member
        }))
    })
    .await
}

pub async fn get_auth_me(state: &AppState, claims: &JwtClaims) -> Result<Value, AppError> {
    try_service("demo_auth_service::get_auth_me", async {
        let member = if let Some(mid) = claims.member_id {
            zalo_auth_repository::find_member_summary_by_id(&state.db, mid, claims.tenant_id)
                .await?
        } else {
            None
        };

        Ok(json!({
            "sub": claims.sub,
            "role": claims.role,
            "tenant_id": claims.tenant_id,
            "store_id": claims.store_id,
            "is_guest": claims.is_guest,
            "member": member
        }))
    })
    .await
}
