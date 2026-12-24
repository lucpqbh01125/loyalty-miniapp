use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoundingMode {
    Floor,
    Round,
    Ceil,
}

impl RoundingMode {
    pub fn from_db_str(raw: &str) -> Self {
        match raw.to_uppercase().as_str() {
            "FLOOR" => Self::Floor,
            "CEIL" => Self::Ceil,
            _ => Self::Round,
        }
    }

    pub fn as_db_str(&self) -> &'static str {
        match self {
            Self::Floor => "FLOOR",
            Self::Round => "ROUND",
            Self::Ceil => "CEIL",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RuleConfig {
    pub version: i32,
    pub vnd_per_point: i64,
    pub tier_multipliers: Value,
    pub rounding_mode: RoundingMode,
    pub max_points_per_bill: Option<i64>,
}

impl RuleConfig {
    pub fn multiplier_for_tier(&self, tier: &str) -> Decimal {
        let fallback = match tier {
            "DIAMOND" => Decimal::new(20, 1),
            "GOLD" => Decimal::new(15, 1),
            _ => Decimal::ONE,
        };
        let Some(raw) = self.tier_multipliers.get(tier) else {
            return fallback;
        };
        if let Some(num_str) = raw.as_str() {
            return num_str.parse::<Decimal>().unwrap_or(fallback);
        }
        if let Some(f) = raw.as_f64() {
            return Decimal::try_from(f).unwrap_or(fallback);
        }
        fallback
    }
}

#[derive(Debug, Clone)]
pub struct ActiveMultiplierCampaign {
    pub code: String,
    pub name: String,
    pub multiplier: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointsCalculation {
    pub net_amount_vnd: i64,
    pub vnd_per_point: i64,
    pub base_points: i64,
    pub member_tier: String,
    pub tier_multiplier: Decimal,
    pub after_tier: Decimal,
    pub campaign_multiplier: Decimal,
    pub campaign_code: Option<String>,
    pub campaign_name: Option<String>,
    pub after_campaign: Decimal,
    pub rounding_mode: String,
    pub capped: bool,
    pub max_points_per_bill: Option<i64>,
    pub final_points: i64,
    pub rule_version: i32,
}

pub fn calculate_points(
    net_amount_vnd: i64,
    member_tier: &str,
    rule: &RuleConfig,
    active_campaigns: &[ActiveMultiplierCampaign],
) -> PointsCalculation {
    let safe_amount = net_amount_vnd.max(0);
    let divisor = rule.vnd_per_point.max(1);
    let base_points = safe_amount / divisor;
    let base_dec = Decimal::from(base_points);

    let tier_multiplier = rule.multiplier_for_tier(member_tier);
    let after_tier = base_dec * tier_multiplier;

    let best_campaign = active_campaigns
        .iter()
        .filter(|c| c.multiplier > Decimal::ONE)
        .max_by(|a, b| a.multiplier.cmp(&b.multiplier));

    let (campaign_multiplier, campaign_code, campaign_name) = match best_campaign {
        Some(c) => (c.multiplier, Some(c.code.clone()), Some(c.name.clone())),
        None => (Decimal::ONE, None, None),
    };

    let after_campaign = after_tier * campaign_multiplier;

    let rounded_dec = match rule.rounding_mode {
        RoundingMode::Floor => after_campaign.round_dp_with_strategy(0, RoundingStrategy::ToZero),
        RoundingMode::Round => {
            after_campaign.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        }
        RoundingMode::Ceil => {
            after_campaign.round_dp_with_strategy(0, RoundingStrategy::AwayFromZero)
        }
    };

    let mut final_points = rounded_dec.to_i64().unwrap_or(0).max(0);
    let mut capped = false;
    if let Some(cap) = rule.max_points_per_bill {
        if cap > 0 && final_points > cap {
            final_points = cap;
            capped = true;
        }
    }

    PointsCalculation {
        net_amount_vnd: safe_amount,
        vnd_per_point: divisor,
        base_points,
        member_tier: member_tier.to_string(),
        tier_multiplier,
        after_tier,
        campaign_multiplier,
        campaign_code,
        campaign_name,
        after_campaign,
        rounding_mode: rule.rounding_mode.as_db_str().to_string(),
        capped,
        max_points_per_bill: rule.max_points_per_bill,
        final_points,
        rule_version: rule.version,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_rule() -> RuleConfig {
        RuleConfig {
            version: 1,
            vnd_per_point: 10_000,
            tier_multipliers: json!({
                "STANDARD": 1.0,
                "GOLD": 1.5,
                "DIAMOND": 2.0
            }),
            rounding_mode: RoundingMode::Round,
            max_points_per_bill: None,
        }
    }

    #[test]
    fn matches_doc_md_simulator_pipeline_350k_gold_x2() {
        let rule = sample_rule();
        let campaigns = vec![ActiveMultiplierCampaign {
            code: "FRIDAY_X2".into(),
            name: "Happy Friday x2".into(),
            multiplier: Decimal::from(2),
        }];
        let calc = calculate_points(350_000, "GOLD", &rule, &campaigns);
        assert_eq!(calc.base_points, 35);
        assert_eq!(calc.after_tier, Decimal::new(525, 1));
        assert_eq!(calc.after_campaign, Decimal::new(1050, 1));
        assert_eq!(calc.final_points, 105);
        assert!(!calc.capped);
    }

    #[test]
    fn matches_doc_md_split_view_bill_110k_gold_x2() {
        let rule = sample_rule();
        let campaigns = vec![ActiveMultiplierCampaign {
            code: "FRIDAY_X2".into(),
            name: "Happy Friday x2".into(),
            multiplier: Decimal::from(2),
        }];
        let calc = calculate_points(110_000, "GOLD", &rule, &campaigns);
        assert_eq!(calc.base_points, 11);
        assert_eq!(calc.final_points, 33);
    }

    #[test]
    fn rounding_modes_and_cap_work_deterministically() {
        let mut rule = sample_rule();
        rule.rounding_mode = RoundingMode::Floor;
        // 110,000 -> 11 * 1.5 = 16.5 -> floor = 16
        let floor_calc = calculate_points(110_000, "GOLD", &rule, &[]);
        assert_eq!(floor_calc.final_points, 16);

        rule.rounding_mode = RoundingMode::Round;
        // 16.5 -> round away from zero = 17
        let round_calc = calculate_points(110_000, "GOLD", &rule, &[]);
        assert_eq!(round_calc.final_points, 17);

        rule.max_points_per_bill = Some(15);
        let capped_calc = calculate_points(110_000, "GOLD", &rule, &[]);
        assert_eq!(capped_calc.final_points, 15);
        assert!(capped_calc.capped);
    }
}
