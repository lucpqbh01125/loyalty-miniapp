use serde::Serialize;

use crate::common::error::AppError;
use crate::common::i18n::{t_args, ts};

pub const ENTRY_EARN_BILL: &str = "EARN_BILL";
pub const ENTRY_WELCOME_BONUS: &str = "WELCOME_BONUS";
pub const ENTRY_MISSION_REWARD: &str = "MISSION_REWARD";
pub const ENTRY_REFERRAL_BONUS: &str = "REFERRAL_BONUS";
pub const ENTRY_REDEEM_LOCK: &str = "REDEEM_LOCK";
pub const ENTRY_REDEEM_COMMIT: &str = "REDEEM_COMMIT";
pub const ENTRY_REDEEM_RELEASE: &str = "REDEEM_RELEASE";
pub const ENTRY_REFUND_COMPENSATE: &str = "REFUND_COMPENSATE";
pub const ENTRY_MANUAL_ADJUST: &str = "MANUAL_ADJUST";
#[allow(dead_code)]
pub const ENTRY_EXPIRE: &str = "EXPIRE";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BalanceSnapshot {
    pub available_points: i64,
    pub locked_points: i64,
}

pub fn apply_ledger_delta(
    current: BalanceSnapshot,
    points_delta: i64,
    locked_delta: i64,
) -> Result<BalanceSnapshot, AppError> {
    let next_available = current
        .available_points
        .checked_add(points_delta)
        .ok_or_else(|| AppError::Conflict(ts("ledger_avail_overflow")))?;
    let next_locked = current
        .locked_points
        .checked_add(locked_delta)
        .ok_or_else(|| AppError::Conflict(ts("ledger_locked_overflow")))?;

    if next_available < 0 {
        return Err(AppError::Conflict(t_args(
            "ledger_insufficient_avail",
            &[
                &current.available_points.to_string(),
                &points_delta.to_string(),
            ],
        )));
    }
    if next_locked < 0 {
        return Err(AppError::Conflict(t_args(
            "ledger_insufficient_locked",
            &[
                &current.locked_points.to_string(),
                &locked_delta.to_string(),
            ],
        )));
    }

    Ok(BalanceSnapshot {
        available_points: next_available,
        locked_points: next_locked,
    })
}

pub fn compute_refund_compensation(points_earned: i64, current_available: i64) -> (i64, i64) {
    let target = points_earned.max(0);
    let deductible = target.min(current_available.max(0));
    let shortfall = (target - deductible).max(0);
    (-deductible, shortfall)
}

#[derive(Debug, Clone)]
pub struct LedgerRowForReconcile {
    pub points_delta: i64,
    pub locked_delta: i64,
    pub balance_after: i64,
    pub locked_after: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemberReconcileResult {
    pub is_balanced: bool,
    pub computed_available: i64,
    pub computed_locked: i64,
    pub recorded_available: i64,
    pub recorded_locked: i64,
    pub entry_count: usize,
    pub mismatch_note: Option<String>,
}

pub fn reconcile_member_ledger(
    entries_chronological: &[LedgerRowForReconcile],
    recorded_available: i64,
    recorded_locked: i64,
) -> MemberReconcileResult {
    let mut running_available: i64 = 0;
    let mut running_locked: i64 = 0;
    let mut mismatch_note = None;

    for (idx, row) in entries_chronological.iter().enumerate() {
        running_available += row.points_delta;
        running_locked += row.locked_delta;
        if running_available != row.balance_after || running_locked != row.locked_after {
            mismatch_note = Some(t_args(
                "ledger_snapshot_mismatch",
                &[
                    &(idx + 1).to_string(),
                    &running_available.to_string(),
                    &running_locked.to_string(),
                    &row.balance_after.to_string(),
                    &row.locked_after.to_string(),
                ],
            ));
            break;
        }
    }

    let final_match = running_available == recorded_available && running_locked == recorded_locked;
    if !final_match && mismatch_note.is_none() {
        mismatch_note = Some(t_args(
            "ledger_balance_mismatch",
            &[
                &running_available.to_string(),
                &running_locked.to_string(),
                &recorded_available.to_string(),
                &recorded_locked.to_string(),
            ],
        ));
    }

    MemberReconcileResult {
        is_balanced: mismatch_note.is_none() && final_match,
        computed_available: running_available,
        computed_locked: running_locked,
        recorded_available,
        recorded_locked,
        entry_count: entries_chronological.len(),
        mismatch_note,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_lifecycle_reconciles_from_zero() {
        let mut bal = BalanceSnapshot {
            available_points: 0,
            locked_points: 0,
        };
        let mut rows = Vec::new();

        // 1. Earn +1000
        bal = apply_ledger_delta(bal, 1000, 0).expect("earn");
        rows.push(LedgerRowForReconcile {
            points_delta: 1000,
            locked_delta: 0,
            balance_after: bal.available_points,
            locked_after: bal.locked_points,
        });

        // 2. Reserve reward 500
        bal = apply_ledger_delta(bal, -500, 500).expect("reserve");
        rows.push(LedgerRowForReconcile {
            points_delta: -500,
            locked_delta: 500,
            balance_after: bal.available_points,
            locked_after: bal.locked_points,
        });

        // 3. Confirm reward 500
        bal = apply_ledger_delta(bal, 0, -500).expect("confirm");
        rows.push(LedgerRowForReconcile {
            points_delta: 0,
            locked_delta: -500,
            balance_after: bal.available_points,
            locked_after: bal.locked_points,
        });

        // 4. Refund bill -33
        let (refund_delta, shortfall) = compute_refund_compensation(33, bal.available_points);
        assert_eq!(refund_delta, -33);
        assert_eq!(shortfall, 0);
        bal = apply_ledger_delta(bal, refund_delta, 0).expect("refund");
        rows.push(LedgerRowForReconcile {
            points_delta: refund_delta,
            locked_delta: 0,
            balance_after: bal.available_points,
            locked_after: bal.locked_points,
        });

        assert_eq!(bal.available_points, 467);
        assert_eq!(bal.locked_points, 0);

        let rec = reconcile_member_ledger(&rows, 467, 0);
        assert!(rec.is_balanced);
        assert!(rec.mismatch_note.is_none());
    }

    #[test]
    fn rejects_negative_balance() {
        let bal = BalanceSnapshot {
            available_points: 100,
            locked_points: 0,
        };
        assert!(apply_ledger_delta(bal, -150, 0).is_err());
    }

    #[test]
    fn mission_and_referral_rewards_reconcile_cleanly() {
        let mut bal = BalanceSnapshot {
            available_points: 0,
            locked_points: 0,
        };
        let mut rows = Vec::new();
        for delta in [15_i64, 25, 40, 20] {
            bal = apply_ledger_delta(bal, delta, 0).expect("mission/referral");
            rows.push(LedgerRowForReconcile {
                points_delta: delta,
                locked_delta: 0,
                balance_after: bal.available_points,
                locked_after: bal.locked_points,
            });
        }
        assert_eq!(bal.available_points, 100);
        let rec = reconcile_member_ledger(&rows, 100, 0);
        assert!(rec.is_balanced);
        assert!(rec.mismatch_note.is_none());
    }
}
