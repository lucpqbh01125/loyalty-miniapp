mod catalog_common;
mod catalog_controllers;
mod catalog_platform;
mod catalog_pos_webhook;
mod catalog_services_a;
mod catalog_services_b;
mod catalog_services_c;
mod catalog_validation;
mod catalog_workflow;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::constants::headers::ACCEPT_LANGUAGE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    Vi,
    En,
}

tokio::task_local! {
    pub static REQUEST_LOCALE: Locale;
}

impl Locale {
    pub fn as_code(self) -> &'static str {
        match self {
            Locale::Vi => "vi",
            Locale::En => "en",
        }
    }

    pub fn from_accept_language(raw: Option<&str>) -> Self {
        let Some(header) = raw else {
            return Locale::Vi;
        };
        let primary = header
            .split(',')
            .next()
            .unwrap_or_default()
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match primary.as_str() {
            "en" => Locale::En,
            _ => Locale::Vi,
        }
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Locale {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let raw = parts
            .headers
            .get(ACCEPT_LANGUAGE)
            .and_then(|v| v.to_str().ok());
        Ok(Locale::from_accept_language(raw))
    }
}

pub fn current_locale() -> Locale {
    REQUEST_LOCALE.try_with(|l| *l).unwrap_or(Locale::Vi)
}

pub const ALL_MESSAGE_KEYS: &[&str] = catalog_common::KEYS;

pub fn all_message_keys() -> Vec<&'static str> {
    let mut keys = Vec::new();
    keys.extend_from_slice(catalog_common::KEYS);
    keys.extend_from_slice(catalog_validation::KEYS);
    keys.extend_from_slice(catalog_controllers::KEYS);
    keys.extend_from_slice(catalog_services_a::KEYS);
    keys.extend_from_slice(catalog_services_b::KEYS);
    keys.extend_from_slice(catalog_services_c::KEYS);
    keys.extend_from_slice(catalog_platform::KEYS);
    keys.extend_from_slice(catalog_pos_webhook::KEYS);
    keys.extend_from_slice(catalog_workflow::KEYS);
    keys
}

pub fn msg(locale: Locale, key: &str) -> &'static str {
    if let Some(v) = catalog_common::lookup(locale, key) {
        return v;
    }
    if let Some(v) = catalog_validation::lookup(locale, key) {
        return v;
    }
    if let Some(v) = catalog_controllers::lookup(locale, key) {
        return v;
    }
    if let Some(v) = catalog_services_a::lookup(locale, key) {
        return v;
    }
    if let Some(v) = catalog_services_b::lookup(locale, key) {
        return v;
    }
    if let Some(v) = catalog_services_c::lookup(locale, key) {
        return v;
    }
    if let Some(v) = catalog_platform::lookup(locale, key) {
        return v;
    }
    if let Some(v) = catalog_pos_webhook::lookup(locale, key) {
        return v;
    }
    if let Some(v) = catalog_workflow::lookup(locale, key) {
        return v;
    }
    match locale {
        Locale::Vi => "Yêu cầu không hợp lệ",
        Locale::En => "Invalid request",
    }
}

pub fn t(key: &str) -> &'static str {
    msg(current_locale(), key)
}

pub fn ts(key: &str) -> String {
    t(key).to_string()
}

pub fn msg_args(locale: Locale, key: &str, args: &[&str]) -> String {
    let mut rendered = msg(locale, key).to_string();
    for (idx, val) in args.iter().enumerate() {
        let placeholder = format!("{{{idx}}}");
        rendered = rendered.replace(&placeholder, val);
    }
    rendered
}

pub fn t_args(key: &str, args: &[&str]) -> String {
    msg_args(current_locale(), key, args)
}
