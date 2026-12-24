use chrono::{Duration, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::auth::{hmac_sha256_hex, sign_jwt, JwtClaims, ROLE_CUSTOMER};
use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};
use crate::common::try_catch::try_service;
use crate::models::auth::{ZaloGraphProfile, ZaloTokenResponse};
use crate::repositories::zalo_auth_repository;
use crate::services::auth_service::dtos::auth_dto::ZaloExchangeRequest;
use crate::state::AppState;

pub async fn exchange_zalo_auth(
    state: &AppState,
    payload: ZaloExchangeRequest,
) -> Result<Value, AppError> {
    try_service("zalo_oauth_service::exchange_zalo_auth", async {
        if state.config.zalo_app_secret.trim().is_empty()
            || state.config.zalo_app_secret.contains("REPLACE_WITH")
        {
            return Err(AppError::BadRequest(ts("svc.zalo.secret_missing")));
        }

        let (access_token, resolved_tenant_id) = if let Some(direct_token) = payload
            .zalo_access_token
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let tid = match payload.tenant_id {
                Some(t) => t,
                None => zalo_auth_repository::find_first_active_tenant_id(&state.db)
                    .await?
                    .ok_or_else(|| AppError::NotFound(ts("svc.auth.no_active_tenant")))?,
            };
            (direct_token.to_string(), tid)
        } else {
            let code = payload
                .code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| AppError::Validation(ts("svc.zalo.code_or_token_missing")))?;
            let oauth_state = payload
                .state
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| AppError::Validation(ts("svc.zalo.pkce_state_missing")))?;

            let pkce = {
                let mut store = state.zalo_pkce_store.write().await;
                store.remove(oauth_state)
            }
            .ok_or_else(|| AppError::BadRequest(ts("svc.zalo.pkce_expired")))?;
            tracing::debug!(redirect_uri = %pkce.redirect_uri, "Exchanging Zalo OAuth PKCE code");

            let form = [
                ("app_id", state.config.zalo_app_id.as_str()),
                ("code", code),
                ("grant_type", "authorization_code"),
                ("code_verifier", pkce.code_verifier.as_str()),
            ];

            let token_res = state
                .http_client
                .post("https://oauth.zaloapp.com/v4/access_token")
                .header("secret_key", &state.config.zalo_app_secret)
                .form(&form)
                .send()
                .await
                .map_err(|e| {
                    tracing::error!(error = %e, "Zalo OAuth token request failed");
                    AppError::External(ts("svc.zalo.oauth_connect_failed"))
                })?;

            let token_body: ZaloTokenResponse = token_res.json().await.map_err(|e| {
                tracing::error!(error = %e, "Zalo OAuth token JSON parse failed");
                AppError::External(ts("svc.zalo.oauth_invalid_response"))
            })?;

            let access_token = token_body.access_token.ok_or_else(|| {
                let detail = token_body
                    .error_description
                    .or(token_body.error_name)
                    .unwrap_or_else(|| ts("svc.zalo.oauth_exchange_failed"));
                AppError::External(t_args("svc.zalo.oauth_rejected", &[&detail]))
            })?;

            (access_token, payload.tenant_id.unwrap_or(pkce.tenant_id))
        };

        let mut req = state
            .http_client
            .get("https://graph.zalo.me/v2.0/me?fields=id,name,picture")
            .header("access_token", &access_token);

        if state.config.zalo_enable_appsecret_proof {
            let proof = hmac_sha256_hex(&state.config.zalo_app_secret, &access_token)?;
            req = req.header("appsecret_proof", proof);
        }

        let profile_res = req.send().await.map_err(|e| {
            tracing::error!(error = %e, "Zalo Graph profile request failed");
            AppError::External(ts("svc.zalo.graph_connect_failed"))
        })?;

        let profile: ZaloGraphProfile = profile_res.json().await.map_err(|e| {
            tracing::error!(error = %e, "Zalo Graph profile JSON parse failed");
            AppError::External(ts("svc.zalo.graph_invalid_response"))
        })?;

        if let Some(err_code) = profile.error {
            if err_code != 0 {
                let raw_msg = profile.message.unwrap_or_default();
                let code_str = err_code.to_string();
                if err_code == -216 || raw_msg.to_ascii_lowercase().contains("appsecret_proof") {
                    return Err(AppError::External(t_args(
                        "svc.zalo.appsecret_proof_mismatch",
                        &[&state.config.zalo_app_id, &code_str, &raw_msg],
                    )));
                }
                return Err(AppError::External(t_args(
                    "svc.zalo.graph_error",
                    &[&code_str, &raw_msg],
                )));
            }
        }

        let zalo_user_id = profile
            .id
            .ok_or_else(|| AppError::External(ts("svc.zalo.graph_missing_user_id")))?;
        let zalo_name = profile
            .name
            .unwrap_or_else(|| ts("svc.zalo.default_member_name"));
        let avatar_url = profile
            .picture
            .as_ref()
            .and_then(|p| p.pointer("/data/url"))
            .and_then(Value::as_str)
            .map(ToString::to_string);

        let tenant_code =
            zalo_auth_repository::fetch_tenant_code(&state.db, resolved_tenant_id).await?;
        let existing = zalo_auth_repository::find_member_by_zalo_user_id(
            &state.db,
            resolved_tenant_id,
            &zalo_user_id,
        )
        .await?;

        let member = if let Some(m) = existing {
            zalo_auth_repository::update_member_zalo_profile(
                &state.db,
                m.id,
                &zalo_name,
                avatar_url.as_deref(),
            )
            .await?;
            m
        } else {
            let prefix: String = tenant_code.chars().take(2).collect();
            let suffix = &Uuid::new_v4().to_string().replace('-', "")[..4].to_uppercase();
            let member_code = format!("MBR-{prefix}-Z{suffix}");
            zalo_auth_repository::insert_zalo_member(
                &state.db,
                resolved_tenant_id,
                &member_code,
                &zalo_user_id,
                &zalo_name,
                avatar_url.as_deref(),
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
                "avatar_url": avatar_url
            }
        }))
    })
    .await
}
