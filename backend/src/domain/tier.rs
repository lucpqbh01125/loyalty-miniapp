use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const TIER_STANDARD: &str = "STANDARD";
pub const TIER_GOLD: &str = "GOLD";
pub const TIER_DIAMOND: &str = "DIAMOND";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierThresholds {
    pub gold: i64,
    pub diamond: i64,
}

impl Default for TierThresholds {
    fn default() -> Self {
        Self {
            gold: 1000,
            diamond: 3000,
        }
    }
}

impl TierThresholds {
    pub fn from_json(value: &Value) -> Self {
        let gold = value.get("GOLD").and_then(Value::as_i64).unwrap_or(1000);
        let diamond = value.get("DIAMOND").and_then(Value::as_i64).unwrap_or(3000);
        Self { gold, diamond }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierProgress {
    pub current_tier: String,
    pub next_tier: Option<String>,
    pub lifetime_points: i64,
    pub next_tier_threshold: Option<i64>,
    pub points_to_next_tier: i64,
    pub progress_percent: u8,
}

pub fn tier_rank(tier: &str) -> u8 {
    match tier {
        TIER_DIAMOND => 3,
        TIER_GOLD => 2,
        _ => 1,
    }
}

pub fn meets_min_tier(member_tier: &str, min_tier: &str) -> bool {
    tier_rank(member_tier) >= tier_rank(min_tier)
}

pub fn evaluate_tier(lifetime_points: i64, thresholds: &TierThresholds) -> &'static str {
    if lifetime_points >= thresholds.diamond {
        TIER_DIAMOND
    } else if lifetime_points >= thresholds.gold {
        TIER_GOLD
    } else {
        TIER_STANDARD
    }
}

pub fn compute_tier_progress(
    current_tier: &str,
    lifetime_points: i64,
    thresholds: &TierThresholds,
) -> TierProgress {
    match current_tier {
        TIER_DIAMOND => TierProgress {
            current_tier: TIER_DIAMOND.to_string(),
            next_tier: None,
            lifetime_points,
            next_tier_threshold: None,
            points_to_next_tier: 0,
            progress_percent: 100,
        },
        TIER_GOLD => {
            let needed = (thresholds.diamond - lifetime_points).max(0);
            let span = (thresholds.diamond - thresholds.gold).max(1);
            let gained = (lifetime_points - thresholds.gold).clamp(0, span);
            let pct = ((gained * 100) / span).clamp(0, 100) as u8;
            TierProgress {
                current_tier: TIER_GOLD.to_string(),
                next_tier: Some(TIER_DIAMOND.to_string()),
                lifetime_points,
                next_tier_threshold: Some(thresholds.diamond),
                points_to_next_tier: needed,
                progress_percent: pct,
            }
        }
        _ => {
            let needed = (thresholds.gold - lifetime_points).max(0);
            let span = thresholds.gold.max(1);
            let gained = lifetime_points.clamp(0, span);
            let pct = ((gained * 100) / span).clamp(0, 100) as u8;
            TierProgress {
                current_tier: TIER_STANDARD.to_string(),
                next_tier: Some(TIER_GOLD.to_string()),
                lifetime_points,
                next_tier_threshold: Some(thresholds.gold),
                points_to_next_tier: needed,
                progress_percent: pct,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_tier_boundaries_correctly() {
        let thresholds = TierThresholds::default();
        assert_eq!(evaluate_tier(0, &thresholds), TIER_STANDARD);
        assert_eq!(evaluate_tier(999, &thresholds), TIER_STANDARD);
        assert_eq!(evaluate_tier(1000, &thresholds), TIER_GOLD);
        assert_eq!(evaluate_tier(2999, &thresholds), TIER_GOLD);
        assert_eq!(evaluate_tier(3000, &thresholds), TIER_DIAMOND);
    }

    #[test]
    fn checks_min_tier_eligibility() {
        assert!(meets_min_tier(TIER_DIAMOND, TIER_GOLD));
        assert!(meets_min_tier(TIER_GOLD, TIER_GOLD));
        assert!(!meets_min_tier(TIER_STANDARD, TIER_GOLD));
    }

    #[test]
    fn computes_gold_to_diamond_progress() {
        let thresholds = TierThresholds::default();
        let progress = compute_tier_progress(TIER_GOLD, 2000, &thresholds);
        assert_eq!(progress.next_tier.as_deref(), Some(TIER_DIAMOND));
        assert_eq!(progress.points_to_next_tier, 1000);
        assert_eq!(progress.progress_percent, 50);
    }
}
