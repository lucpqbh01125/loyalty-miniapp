pub type SkuSeedTuple = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i64,
    i64,
    &'static str,
    i32,
);

pub type RewardSeedTuple = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i64,
    i64,
    &'static str,
    i32,
);

pub struct TenantSeedSpec {
    pub code: &'static str,
    pub name: &'static str,
    pub saas_plan: &'static str,
    pub api_key: &'static str,
    pub api_key_preview: &'static str,
    pub primary_color: &'static str,
    pub gradient: &'static str,
    pub soft_bg: &'static str,
    pub tagline: &'static str,
    pub member_prefix: &'static str,
    pub stores: Vec<(&'static str, &'static str, &'static str)>,
    pub suppliers: Vec<(&'static str, &'static str, &'static str)>,
    pub skus: Vec<SkuSeedTuple>,
    pub rewards: Vec<RewardSeedTuple>,
}
