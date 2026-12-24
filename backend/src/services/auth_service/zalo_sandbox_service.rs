use chrono::{Duration, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::auth::{sign_jwt, JwtClaims, ROLE_CUSTOMER};
use crate::common::error::AppError;
use crate::common::i18n::{t, ts};
use crate::common::try_catch::try_service;
use crate::repositories::zalo_auth_repository;
use crate::services::auth_service::dtos::auth_dto::{ZaloDomainVerifierRequest, ZaloSandboxRequest};
use crate::state::AppState;

fn extract_verifier_code(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(idx) = trimmed.find("content=") {
        let after = &trimmed[idx + "content=".len()..];
        let quote = after.chars().next().unwrap_or('"');
        if quote == '"' || quote == '\'' {
            let inner = &after[1..];
            if let Some(end) = inner.find(quote) {
                return inner[..end].trim().to_string();
            }
        }
    }
    let without_path = trimmed.rsplit('/').next().unwrap_or(trimmed);
    let without_prefix = without_path
        .strip_prefix("zalo_verifier")
        .unwrap_or(without_path);
    without_prefix
        .strip_suffix(".html")
        .unwrap_or(without_prefix)
        .trim()
        .to_string()
}

pub async fn zalo_sandbox_login(
    state: &AppState,
    payload: ZaloSandboxRequest,
) -> Result<Value, AppError> {
    try_service("zalo_sandbox_service::zalo_sandbox_login", async {
        if !state.config.demo_mode {
            return Err(AppError::Forbidden(ts("svc.zalo.sandbox_demo_only")));
        }

        let resolved_tenant_id = match payload.tenant_id {
            Some(t) => t,
            None => zalo_auth_repository::find_first_active_tenant_id(&state.db)
                .await?
                .ok_or_else(|| AppError::NotFound(ts("svc.auth.no_active_tenant")))?,
        };

        let tenant_code =
            zalo_auth_repository::fetch_tenant_code(&state.db, resolved_tenant_id).await?;

        let (zalo_user_id, default_name) = if payload.force_new_consent {
            let short = &Uuid::new_v4().simple().to_string()[..8];
            (format!("zalo_sbx_{short}"), t("svc.zalo.sandbox_new_guest"))
        } else {
            (
                format!("zalo_sandbox_{}", state.config.zalo_app_id),
                t("svc.zalo.sandbox_member"),
            )
        };

        let zalo_name = payload
            .zalo_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(default_name)
            .to_string();

        let existing = zalo_auth_repository::find_member_by_zalo_user_id(
            &state.db,
            resolved_tenant_id,
            &zalo_user_id,
        )
        .await?;

        let member = if let Some(m) = existing {
            m
        } else {
            let prefix: String = tenant_code.chars().take(2).collect();
            let suffix = &Uuid::new_v4().simple().to_string()[..4].to_uppercase();
            let member_code = format!("MBR-{prefix}-Z{suffix}");
            zalo_auth_repository::insert_sandbox_member(
                &state.db,
                resolved_tenant_id,
                &member_code,
                &zalo_user_id,
                &zalo_name,
                payload.force_new_consent,
            )
            .await?
        };

        let needs_consent = member.consent_accepted_at.is_none();
        let claims = JwtClaims {
            sub: format!("zalo:{zalo_user_id}"),
            tenant_id: resolved_tenant_id,
            role: ROLE_CUSTOMER.to_string(),
            store_id: None,
            member_id: Some(member.id),
            is_guest: false,
            exp: (Utc::now() + Duration::hours(state.config.jwt_expires_hours)).timestamp(),
        };
        let token = sign_jwt(&claims, &state.config.jwt_secret)?;

        Ok(json!({
            "token": token,
            "tenant_id": resolved_tenant_id,
            "needs_consent": needs_consent,
            "member": member,
            "zalo_profile": {
                "id": zalo_user_id,
                "name": zalo_name,
                "avatar_url": Value::Null,
                "mode": "sandbox"
            }
        }))
    })
    .await
}

pub async fn set_zalo_domain_verifier(
    state: &AppState,
    payload: ZaloDomainVerifierRequest,
) -> Result<Value, AppError> {
    try_service("zalo_sandbox_service::set_zalo_domain_verifier", async {
        let clean = extract_verifier_code(&payload.code);
        if clean.is_empty()
            || !clean
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(AppError::Validation(ts("svc.zalo.verifier_invalid")));
        }

        {
            let mut slot = state.zalo_domain_verifier.write().await;
            *slot = Some(clean.clone());
        }

        Ok(json!({
            "code": clean,
            "file_path": format!("/zalo_verifier{clean}.html"),
            "meta_tag": format!("<meta name=\"zalo-platform-site-verification\" content=\"{clean}\" />")
        }))
    })
    .await
}

pub async fn get_zalo_domain_verifier_html(state: &AppState) -> Result<String, AppError> {
    try_service(
        "zalo_sandbox_service::get_zalo_domain_verifier_html",
        async {
            let code = state
                .zalo_domain_verifier
                .read()
                .await
                .clone()
                .unwrap_or_else(|| "unconfigured".to_string());

            Ok(format!(
                "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\" /><meta name=\"zalo-platform-site-verification\" content=\"{code}\" /></head><body>There Is No Limit To What You Can Accomplish Using Zalo! - {code}</body></html>"
            ))
        },
    )
    .await
}
