use chrono::{DateTime, Utc};
use rand::Rng;

use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};

pub const STATUS_RESERVED: &str = "RESERVED";
pub const STATUS_CONFIRMED: &str = "CONFIRMED";
pub const STATUS_CANCELLED: &str = "CANCELLED";
pub const STATUS_EXPIRED: &str = "EXPIRED";

pub fn generate_one_time_code() -> String {
    const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    let suffix: String = (0..6)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect();
    format!("RDM-{suffix}")
}

pub fn validate_confirm_transition(
    current_status: &str,
    expires_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Result<(), AppError> {
    match current_status {
        STATUS_CONFIRMED => Err(AppError::Conflict(ts("redemption_already_used"))),
        STATUS_CANCELLED => Err(AppError::Conflict(ts("redemption_cancelled_by_customer"))),
        STATUS_EXPIRED => Err(AppError::Conflict(ts("redemption_expired"))),
        STATUS_RESERVED => {
            if now > expires_at {
                Err(AppError::Conflict(ts("redemption_expired")))
            } else {
                Ok(())
            }
        }
        other => Err(AppError::Conflict(t_args(
            "redemption_invalid_status",
            &[other],
        ))),
    }
}

pub fn validate_cancel_transition(current_status: &str) -> Result<(), AppError> {
    match current_status {
        STATUS_RESERVED => Ok(()),
        STATUS_CONFIRMED => Err(AppError::Conflict(ts("redemption_cannot_cancel_confirmed"))),
        STATUS_CANCELLED => Err(AppError::Conflict(ts("redemption_already_cancelled"))),
        STATUS_EXPIRED => Err(AppError::Conflict(ts("redemption_already_expired"))),
        other => Err(AppError::Conflict(t_args(
            "redemption_invalid_status",
            &[other],
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn validates_confirm_and_rejects_double_confirm_or_expired() {
        let now = Utc::now();
        let future = now + Duration::minutes(10);
        let past = now - Duration::minutes(1);

        assert!(validate_confirm_transition(STATUS_RESERVED, future, now).is_ok());
        assert!(validate_confirm_transition(STATUS_CONFIRMED, future, now).is_err());
        assert!(validate_confirm_transition(STATUS_CANCELLED, future, now).is_err());
        assert!(validate_confirm_transition(STATUS_RESERVED, past, now).is_err());
    }

    #[test]
    fn generates_readable_one_time_code() {
        let code = generate_one_time_code();
        assert!(code.starts_with("RDM-"));
        assert_eq!(code.len(), 10);
    }
}
