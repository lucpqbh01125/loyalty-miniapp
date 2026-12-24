use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use crate::common::i18n::{t, ts};
use crate::common::validation::FieldError;
use crate::constants::pg_codes::{CHECK_VIOLATION, FOREIGN_KEY_VIOLATION, UNIQUE_VIOLATION};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Validation(String),
    #[error("{message}")]
    ValidationFields {
        message: String,
        errors: Vec<FieldError>,
    },
    #[error("{0}")]
    External(String),
    #[error("Internal server error")]
    Internal(String),
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    success: bool,
    message: String,
    error_code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    errors: Option<Vec<FieldError>>,
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            sqlx::Error::RowNotFound => AppError::NotFound(ts("row_not_found")),
            sqlx::Error::Database(db_err) => {
                if let Some(code) = db_err.code() {
                    if code == UNIQUE_VIOLATION {
                        return AppError::Conflict(ts("duplicate_conflict"));
                    }
                    if code == CHECK_VIOLATION {
                        return AppError::Conflict(ts("check_violation"));
                    }
                    if code == FOREIGN_KEY_VIOLATION {
                        return AppError::BadRequest(ts("fk_violation"));
                    }
                }
                tracing::error!(error = %err, "Database error");
                AppError::Internal(err.to_string())
            }
            _ => {
                tracing::error!(error = %err, "SQLx error");
                AppError::Internal(err.to_string())
            }
        }
    }
}

impl From<sea_orm::DbErr> for AppError {
    fn from(err: sea_orm::DbErr) -> Self {
        match &err {
            sea_orm::DbErr::RecordNotFound(_) => AppError::NotFound(ts("row_not_found")),
            sea_orm::DbErr::Exec(sea_orm::RuntimeErr::SqlxError(sqlx_err))
            | sea_orm::DbErr::Query(sea_orm::RuntimeErr::SqlxError(sqlx_err)) => {
                if let Some(db_err) = sqlx_err.as_database_error() {
                    if let Some(code) = db_err.code() {
                        if code == UNIQUE_VIOLATION {
                            return AppError::Conflict(ts("duplicate_conflict"));
                        }
                        if code == CHECK_VIOLATION {
                            return AppError::Conflict(ts("check_violation"));
                        }
                        if code == FOREIGN_KEY_VIOLATION {
                            return AppError::BadRequest(ts("fk_violation"));
                        }
                    }
                }
                tracing::error!(error = %err, "SeaORM database error");
                AppError::Internal(err.to_string())
            }
            _ => {
                if let Some(sql_err) = err.sql_err() {
                    match sql_err {
                        sea_orm::SqlErr::UniqueConstraintViolation(_) => {
                            return AppError::Conflict(ts("duplicate_conflict"));
                        }
                        sea_orm::SqlErr::ForeignKeyConstraintViolation(_) => {
                            return AppError::BadRequest(ts("fk_violation"));
                        }
                        _ => {}
                    }
                }
                tracing::error!(error = %err, "SeaORM error");
                AppError::Internal(err.to_string())
            }
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_code, client_message, errors) = match self {
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, "BAD_REQUEST", m, None),
            AppError::Unauthorized(m) => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED", m, None),
            AppError::Forbidden(m) => (StatusCode::FORBIDDEN, "FORBIDDEN", m, None),
            AppError::NotFound(m) => (StatusCode::NOT_FOUND, "NOT_FOUND", m, None),
            AppError::Conflict(m) => (StatusCode::CONFLICT, "CONFLICT", m, None),
            AppError::Validation(m) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
                m,
                None,
            ),
            AppError::ValidationFields { message, errors } => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
                message,
                Some(errors),
            ),
            AppError::External(m) => (StatusCode::BAD_GATEWAY, "EXTERNAL_API_ERROR", m, None),
            AppError::Internal(raw) => {
                tracing::error!(detail = %raw, "Internal server error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_SERVER_ERROR",
                    t("internal_error").to_string(),
                    None,
                )
            }
        };

        let body = ErrorBody {
            success: false,
            message: client_message,
            error_code,
            errors,
        };
        (status, Json(body)).into_response()
    }
}
