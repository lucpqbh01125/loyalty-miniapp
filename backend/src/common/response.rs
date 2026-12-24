use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use crate::common::pagination::NormalizedPagination;

#[derive(Debug, Serialize)]
pub struct PaginationMeta {
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

impl PaginationMeta {
    pub fn new(page: i64, per_page: i64, total: i64) -> Self {
        let total_pages = if per_page > 0 {
            (total.max(0) + per_page - 1) / per_page
        } else {
            0
        };
        Self {
            page,
            per_page,
            total,
            total_pages,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub message: String,
    pub data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<PaginationMeta>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Json<Self> {
        Json(Self {
            success: true,
            message: "OK".to_string(),
            data,
            meta: None,
        })
    }

    pub fn success_with_message(message: impl Into<String>, data: T) -> Json<Self> {
        Json(Self {
            success: true,
            message: message.into(),
            data,
            meta: None,
        })
    }

    pub fn created(message: impl Into<String>, data: T) -> Response {
        (
            StatusCode::CREATED,
            Json(Self {
                success: true,
                message: message.into(),
                data,
                meta: None,
            }),
        )
            .into_response()
    }

    pub fn success_paginated(data: T, page: i64, per_page: i64, total: i64) -> Json<Self> {
        Json(Self {
            success: true,
            message: "OK".to_string(),
            data,
            meta: Some(PaginationMeta::new(page, per_page, total)),
        })
    }

    pub fn success_paginated_meta(data: T, norm: NormalizedPagination, total: i64) -> Json<Self> {
        Self::success_paginated(data, norm.page, norm.per_page, total)
    }

    #[inline]
    pub fn ok(data: T) -> Json<Self> {
        Self::success(data)
    }

    #[inline]
    pub fn ok_with_message(message: impl Into<String>, data: T) -> Json<Self> {
        Self::success_with_message(message, data)
    }

    #[inline]
    pub fn ok_paginated(data: T, page: i64, per_page: i64, total: i64) -> Json<Self> {
        Self::success_paginated(data, page, per_page, total)
    }

    #[inline]
    pub fn ok_paginated_meta(data: T, norm: NormalizedPagination, total: i64) -> Json<Self> {
        Self::success_paginated_meta(data, norm, total)
    }
}
