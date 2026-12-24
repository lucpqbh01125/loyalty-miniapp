use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::i18n::ts;

type HmacSha256 = Hmac<Sha256>;

pub use crate::constants::roles::{
    ROLE_CUSTOMER, ROLE_MERCHANT_ADMIN, ROLE_PLATFORM_ADMIN, ROLE_STAFF_POS,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: String,
    pub tenant_id: Uuid,
    pub role: String,
    pub store_id: Option<Uuid>,
    pub member_id: Option<Uuid>,
    pub is_guest: bool,
    pub exp: i64,
}

#[derive(Debug, Serialize)]
struct JwtHeader {
    alg: &'static str,
    typ: &'static str,
}

pub fn sign_jwt(claims: &JwtClaims, secret: &str) -> Result<String, AppError> {
    let header = JwtHeader {
        alg: "HS256",
        typ: "JWT",
    };
    let header_json = serde_json::to_vec(&header).map_err(|e| AppError::Internal(e.to_string()))?;
    let payload_json = serde_json::to_vec(claims).map_err(|e| AppError::Internal(e.to_string()))?;

    let header_b64 = URL_SAFE_NO_PAD.encode(header_json);
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload_json);
    let signing_input = format!("{header_b64}.{payload_b64}");

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| AppError::Internal(format!("Invalid JWT secret: {e}")))?;
    mac.update(signing_input.as_bytes());
    let signature = mac.finalize().into_bytes();
    let sig_b64 = URL_SAFE_NO_PAD.encode(signature);

    Ok(format!("{signing_input}.{sig_b64}"))
}

pub fn verify_jwt(token: &str, secret: &str) -> Result<JwtClaims, AppError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(AppError::Unauthorized(ts("invalid_token")));
    }

    let signing_input = format!("{}.{}", parts[0], parts[1]);
    let provided_sig = URL_SAFE_NO_PAD
        .decode(parts[2])
        .map_err(|_| AppError::Unauthorized(ts("invalid_token_sig")))?;

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| AppError::Internal(format!("Invalid JWT secret: {e}")))?;
    mac.update(signing_input.as_bytes());
    mac.verify_slice(&provided_sig)
        .map_err(|_| AppError::Unauthorized(ts("token_verify_failed")))?;

    let payload_bytes = URL_SAFE_NO_PAD
        .decode(parts[1])
        .map_err(|_| AppError::Unauthorized(ts("invalid_token_payload")))?;
    let claims: JwtClaims = serde_json::from_slice(&payload_bytes)
        .map_err(|_| AppError::Unauthorized(ts("session_decode_failed")))?;

    if Utc::now().timestamp() > claims.exp {
        return Err(AppError::Unauthorized(ts("expired_token")));
    }

    Ok(claims)
}

pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn hmac_sha256_hex(secret: &str, message: &str) -> Result<String, AppError> {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| AppError::Internal(format!("HMAC key error: {e}")))?;
    mac.update(message.as_bytes());
    Ok(hex::encode(mac.finalize().into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn jwt_sign_and_verify_roundtrip() {
        let claims = JwtClaims {
            sub: "user-1".to_string(),
            tenant_id: Uuid::new_v4(),
            role: ROLE_CUSTOMER.to_string(),
            store_id: None,
            member_id: Some(Uuid::new_v4()),
            is_guest: false,
            exp: (Utc::now() + Duration::hours(1)).timestamp(),
        };
        let secret = "super_secret_test_key_123456";
        let token = sign_jwt(&claims, secret).expect("sign should succeed");
        let decoded = verify_jwt(&token, secret).expect("verify should succeed");
        assert_eq!(decoded.sub, claims.sub);
        assert_eq!(decoded.tenant_id, claims.tenant_id);
        assert_eq!(decoded.role, ROLE_CUSTOMER);
    }

    #[test]
    fn jwt_rejects_tampered_or_expired_token() {
        let claims = JwtClaims {
            sub: "user-1".to_string(),
            tenant_id: Uuid::new_v4(),
            role: ROLE_MERCHANT_ADMIN.to_string(),
            store_id: None,
            member_id: None,
            is_guest: false,
            exp: (Utc::now() - Duration::minutes(1)).timestamp(),
        };
        let secret = "super_secret_test_key_123456";
        let token = sign_jwt(&claims, secret).expect("sign");
        assert!(verify_jwt(&token, secret).is_err());
        assert!(verify_jwt(&token, "wrong_secret").is_err());
    }
}
