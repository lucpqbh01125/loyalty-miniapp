use axum::extract::{FromRequest, Request};
use axum::Json;
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::common::error::AppError;
use crate::common::i18n::{msg, Locale, REQUEST_LOCALE};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FieldError {
    pub field: &'static str,
    pub message: String,
}

impl FieldError {
    pub fn new(field: &'static str, message: impl Into<String>) -> Self {
        Self {
            field,
            message: message.into(),
        }
    }
}

pub trait ValidateRequest {
    fn validate(&mut self) -> Result<(), Vec<FieldError>> {
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + ValidateRequest,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let locale = Locale::from_accept_language(
            req.headers()
                .get(crate::constants::headers::ACCEPT_LANGUAGE)
                .and_then(|v| v.to_str().ok()),
        );
        let Json(mut payload) = Json::<T>::from_request(req, state)
            .await
            .map_err(|_| AppError::BadRequest(msg(locale, "invalid_json").to_string()))?;

        if let Err(errors) = REQUEST_LOCALE.sync_scope(locale, || payload.validate()) {
            let message = errors
                .first()
                .map(|e| e.message.clone())
                .unwrap_or_else(|| msg(locale, "validation_failed").to_string());
            return Err(AppError::ValidationFields { message, errors });
        }

        Ok(ValidatedJson(payload))
    }
}
