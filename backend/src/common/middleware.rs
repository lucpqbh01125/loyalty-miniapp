use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::HeaderMap;
use chrono::Utc;
use uuid::Uuid;

use crate::common::auth::{sha256_hex, verify_jwt, JwtClaims};
use crate::common::error::AppError;
use crate::common::i18n::{msg, Locale};
use crate::constants::headers::{ACCEPT_LANGUAGE, IDEMPOTENCY_KEY, X_API_KEY, X_TENANT_ID};
use crate::constants::plans::PLAN_BASIC;
use crate::constants::roles::{
    ROLE_CUSTOMER, ROLE_MERCHANT_ADMIN, ROLE_PLATFORM_ADMIN, ROLE_STAFF_POS,
};
use crate::repositories::tenant_repository;
use crate::state::AppState;

#[derive(Debug, Clone)]
pub struct AuthContext {
    pub claims: JwtClaims,
    pub locale: Locale,
}

impl AuthContext {
    pub fn tenant_id(&self) -> Uuid {
        self.claims.tenant_id
    }

    pub fn role(&self) -> &str {
        &self.claims.role
    }

    pub fn require_customer(&self) -> Result<(), AppError> {
        if self.claims.role == ROLE_CUSTOMER {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                msg(self.locale, "forbidden_customer").into(),
            ))
        }
    }

    pub fn require_member_id(&self) -> Result<Uuid, AppError> {
        self.require_customer()?;
        self.claims.member_id.ok_or_else(|| {
            AppError::Forbidden(msg(self.locale, "forbidden_member_consent_required").into())
        })
    }

    pub fn require_pos_or_admin(&self) -> Result<(), AppError> {
        if self.claims.role == ROLE_STAFF_POS || self.claims.role == ROLE_MERCHANT_ADMIN {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                msg(self.locale, "forbidden_pos").into(),
            ))
        }
    }

    pub fn require_admin(&self) -> Result<(), AppError> {
        if self.claims.role == ROLE_MERCHANT_ADMIN {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                msg(self.locale, "forbidden_admin").into(),
            ))
        }
    }

    pub fn require_platform_admin(&self) -> Result<(), AppError> {
        if self.claims.role == ROLE_PLATFORM_ADMIN {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                msg(self.locale, "forbidden_platform_admin").into(),
            ))
        }
    }
}

impl FromRequestParts<AppState> for AuthContext {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let locale = Locale::from_accept_language(
            parts
                .headers
                .get(ACCEPT_LANGUAGE)
                .and_then(|v| v.to_str().ok()),
        );

        let auth_header = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized(msg(locale, "missing_auth").into()))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized(msg(locale, "invalid_bearer").into()))?;

        let claims = verify_jwt(token, &state.config.jwt_secret)?;

        if claims.role != ROLE_PLATFORM_ADMIN {
            if let Some(header_tenant) =
                parts.headers.get(X_TENANT_ID).and_then(|v| v.to_str().ok())
            {
                if !header_tenant.trim().is_empty() {
                    let parsed = Uuid::parse_str(header_tenant.trim()).map_err(|_| {
                        AppError::BadRequest(msg(locale, "invalid_tenant_header").into())
                    })?;
                    if parsed != claims.tenant_id {
                        return Err(AppError::Forbidden(msg(locale, "tenant_mismatch").into()));
                    }
                }
            }
        }

        Ok(AuthContext { claims, locale })
    }
}

#[derive(Debug, Clone)]
pub struct OpenApiTenant {
    pub tenant_id: Uuid,
    pub tenant_code: String,
    pub locale: Locale,
}

impl FromRequestParts<AppState> for OpenApiTenant {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let locale = Locale::from_accept_language(
            parts
                .headers
                .get(ACCEPT_LANGUAGE)
                .and_then(|v| v.to_str().ok()),
        );

        let api_key = parts
            .headers
            .get(X_API_KEY)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::Unauthorized(msg(locale, "missing_api_key").into()))?;

        let key_hash = sha256_hex(api_key);

        let tenant = tenant_repository::find_active_tenant_by_api_key_hash(&state.db, &key_hash)
            .await?
            .ok_or_else(|| AppError::Unauthorized(msg(locale, "invalid_api_key").into()))?;

        if tenant.saas_plan == PLAN_BASIC {
            return Err(AppError::Forbidden(
                msg(locale, "basic_plan_no_open_api").into(),
            ));
        }

        if !tenant.open_api_enabled {
            return Err(AppError::Forbidden(
                msg(locale, "platform_open_api_disabled").into(),
            ));
        }

        if tenant.expires_at.is_some_and(|exp| exp < Utc::now()) {
            return Err(AppError::Forbidden(
                msg(locale, "platform_subscription_expired").into(),
            ));
        }

        Ok(OpenApiTenant {
            tenant_id: tenant.id,
            tenant_code: tenant.code,
            locale,
        })
    }
}

pub fn require_idempotency_key(headers: &HeaderMap, locale: Locale) -> Result<String, AppError> {
    headers
        .get(IDEMPOTENCY_KEY)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .ok_or_else(|| AppError::BadRequest(msg(locale, "missing_idempotency_key").into()))
}
