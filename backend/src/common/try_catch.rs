use std::any::Any;
use std::future::Future;
use std::panic::AssertUnwindSafe;

use futures_util::FutureExt;

use crate::common::error::AppError;
use crate::common::i18n::current_locale;
use crate::common::request_id::current_request_id;

fn extract_panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic".to_string()
    }
}

pub async fn try_service<T, F>(context: &'static str, fut: F) -> Result<T, AppError>
where
    F: Future<Output = Result<T, AppError>>,
{
    match AssertUnwindSafe(fut).catch_unwind().await {
        Ok(Ok(val)) => Ok(val),
        Ok(Err(err)) => {
            if matches!(err, AppError::Internal(_) | AppError::External(_)) {
                tracing::error!(
                    context,
                    request_id = %current_request_id(),
                    locale = %current_locale().as_code(),
                    error = %err,
                    "Service exception caught"
                );
            }
            Err(err)
        }
        Err(panic_payload) => {
            let panic_msg = extract_panic_message(panic_payload);
            tracing::error!(
                context,
                request_id = %current_request_id(),
                locale = %current_locale().as_code(),
                panic = %panic_msg,
                "Service panic caught"
            );
            Err(AppError::Internal(format!("{context} panicked: {panic_msg}")))
        }
    }
}

pub async fn try_controller<T, F>(context: &'static str, fut: F) -> Result<T, AppError>
where
    F: Future<Output = Result<T, AppError>>,
{
    match AssertUnwindSafe(fut).catch_unwind().await {
        Ok(Ok(resp)) => Ok(resp),
        Ok(Err(err)) => {
            if matches!(err, AppError::Internal(_) | AppError::External(_)) {
                tracing::error!(
                    context,
                    request_id = %current_request_id(),
                    locale = %current_locale().as_code(),
                    error = %err,
                    "Controller exception caught"
                );
            }
            Err(err)
        }
        Err(panic_payload) => {
            let panic_msg = extract_panic_message(panic_payload);
            tracing::error!(
                context,
                request_id = %current_request_id(),
                locale = %current_locale().as_code(),
                panic = %panic_msg,
                "Controller panic caught"
            );
            Err(AppError::Internal(format!("{context} panicked: {panic_msg}")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn try_service_catches_panics_and_preserves_business_errors() {
        let panicked: Result<(), AppError> = try_service("test_service::boom", async {
            panic!("unexpected db state");
        })
        .await;
        assert!(matches!(panicked, Err(AppError::Internal(_))));

        let business: Result<(), AppError> = try_service("test_service::not_found", async {
            Err(AppError::NotFound("missing".into()))
        })
        .await;
        assert!(matches!(business, Err(AppError::NotFound(_))));
    }

    #[tokio::test]
    async fn try_controller_catches_panics_and_preserves_business_errors() {
        let panicked: Result<(), AppError> = try_controller("test_ctrl::boom", async {
            panic!("unexpected controller crash");
        })
        .await;
        assert!(matches!(panicked, Err(AppError::Internal(_))));

        let business: Result<(), AppError> = try_controller("test_ctrl::conflict", async {
            Err(AppError::Conflict("dup".into()))
        })
        .await;
        assert!(matches!(business, Err(AppError::Conflict(_))));
    }
}
