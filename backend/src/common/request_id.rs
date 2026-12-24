use axum::extract::Request;
use axum::http::{HeaderName, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use uuid::Uuid;

use crate::common::i18n::{Locale, REQUEST_LOCALE};
use crate::constants::headers::{ACCEPT_LANGUAGE, X_REQUEST_ID};

tokio::task_local! {
    pub static CURRENT_REQUEST_ID: String;
}

pub fn current_request_id() -> String {
    CURRENT_REQUEST_ID
        .try_with(Clone::clone)
        .unwrap_or_else(|_| "-".to_string())
}

#[derive(Debug, Clone)]
pub struct RequestId(pub String);

pub fn sanitize_or_generate_request_id(raw: Option<&str>) -> String {
    if let Some(candidate) = raw.map(str::trim) {
        if !candidate.is_empty()
            && candidate.len() <= 64
            && candidate
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return candidate.to_string();
        }
    }
    Uuid::new_v4().to_string()
}

pub async fn request_id_middleware(mut req: Request, next: Next) -> Response {
    let incoming = req
        .headers()
        .get(X_REQUEST_ID)
        .and_then(|v| v.to_str().ok());
    let req_id = sanitize_or_generate_request_id(incoming);
    let locale = Locale::from_accept_language(
        req.headers()
            .get(ACCEPT_LANGUAGE)
            .and_then(|v| v.to_str().ok()),
    );

    req.extensions_mut().insert(RequestId(req_id.clone()));

    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let mut response = REQUEST_LOCALE
        .scope(
            locale,
            CURRENT_REQUEST_ID.scope(req_id.clone(), next.run(req)),
        )
        .await;

    if let Ok(header_val) = HeaderValue::from_str(&req_id) {
        response
            .headers_mut()
            .insert(HeaderName::from_static(X_REQUEST_ID), header_val);
    }

    tracing::debug!(
        request_id = %req_id,
        %method,
        %path,
        status = response.status().as_u16(),
        "HTTP request completed"
    );

    response
}
