use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{Duration, Utc};
use rand::RngCore;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::common::error::AppError;
use crate::common::i18n::ts;
use crate::common::try_catch::try_service;
use crate::repositories::zalo_auth_repository;
use crate::services::auth_service::dtos::auth_dto::ZaloLoginUrlQuery;
use crate::state::{AppState, ZaloPkceSession};

fn generate_random_urlsafe(byte_len: usize) -> String {
    let mut buf = vec![0u8; byte_len];
    rand::thread_rng().fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(buf)
}

pub async fn get_zalo_status(state: &AppState) -> Result<Value, AppError> {
    try_service("zalo_pkce_service::get_zalo_status", async {
        let secret_configured = !state.config.zalo_app_secret.trim().is_empty()
            && !state.config.zalo_app_secret.contains("REPLACE_WITH");
        let verifier_code = state.zalo_domain_verifier.read().await.clone();

        Ok(json!({
            "app_id": state.config.zalo_app_id,
            "secret_configured": secret_configured,
            "appsecret_proof_enabled": state.config.zalo_enable_appsecret_proof,
            "default_redirect_uri": state.config.zalo_redirect_uri,
            "demo_mode": state.config.demo_mode,
            "explorer_url": "https://developers.zalo.me/tools/explorer",
            "domain_verifier_code": verifier_code
        }))
    })
    .await
}

pub async fn get_zalo_login_url(
    state: &AppState,
    query: ZaloLoginUrlQuery,
) -> Result<Value, AppError> {
    try_service("zalo_pkce_service::get_zalo_login_url", async {
        let tenant_id = match query.tenant_id {
            Some(tid) => tid,
            None => zalo_auth_repository::find_first_active_tenant_id(&state.db)
                .await?
                .ok_or_else(|| AppError::NotFound(ts("svc.auth.no_active_tenant")))?,
        };

        let effective_redirect = query
            .redirect_uri
            .as_deref()
            .map(str::trim)
            .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
            .map(ToString::to_string)
            .unwrap_or_else(|| state.config.zalo_redirect_uri.clone());

        let code_verifier = generate_random_urlsafe(32);
        let mut hasher = Sha256::new();
        hasher.update(code_verifier.as_bytes());
        let code_challenge = URL_SAFE_NO_PAD.encode(hasher.finalize());
        let oauth_state = generate_random_urlsafe(24);

        {
            let mut store = state.zalo_pkce_store.write().await;
            let cutoff = Utc::now() - Duration::minutes(15);
            store.retain(|_, v| v.created_at >= cutoff);
            store.insert(
                oauth_state.clone(),
                ZaloPkceSession {
                    code_verifier,
                    tenant_id,
                    redirect_uri: effective_redirect.clone(),
                    created_at: Utc::now(),
                },
            );
        }

        let redirect_encoded = urlencoding::encode(&effective_redirect);
        let auth_url = format!(
            "https://oauth.zaloapp.com/v4/permission?app_id={}&redirect_uri={}&code_challenge={}&state={}",
            state.config.zalo_app_id, redirect_encoded, code_challenge, oauth_state
        );

        Ok(json!({
            "app_id": state.config.zalo_app_id,
            "redirect_uri": effective_redirect,
            "is_https": effective_redirect.starts_with("https://"),
            "state": oauth_state,
            "tenant_id": tenant_id,
            "authorization_url": auth_url
        }))
    })
    .await
}
