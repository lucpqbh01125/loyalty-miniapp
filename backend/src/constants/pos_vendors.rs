pub const POS_VENDORS: &[&str] = &[
    "KIOTVIET",
    "SAPO",
    "HARAVAN",
    "IPOS",
    "POSAPP",
    "CUKCUK",
    "POS365",
    "CUSTOM_API",
];

pub fn is_valid_pos_vendor(vendor: &str) -> bool {
    POS_VENDORS.contains(&vendor)
}
