use crate::seed::specs_coffee::coffee_spec;
use crate::seed::specs_green_mart::green_mart_spec;
use crate::seed::types::TenantSeedSpec;

pub fn garden_spec() -> TenantSeedSpec {
    TenantSeedSpec {
        code: "GARDEN",
        name: "Primera Urban Garden",
        saas_plan: "BASIC",
        api_key: "gd_live_demo_key_2026",
        api_key_preview: "gd_live_••••_2026",
        primary_color: "#1D4ED8",
        gradient: "linear-gradient(135deg, #2563EB 0%, #0F2557 100%)",
        soft_bg: "#EFF6FF",
        tagline: "Nhà vườn đô thị — Chăm cây tích điểm",
        member_prefix: "GD",
        stores: vec![
            (
                "GD-Q2",
                "Nhà vườn An Phú",
                "18 Song Hành, TP. Thủ Đức, TP.HCM",
            ),
            (
                "GD-GV",
                "Nhà vườn Gò Vấp",
                "89 Phan Văn Trị, Gò Vấp, TP.HCM",
            ),
        ],
        suppliers: vec![
            ("NCC-SD", "Làng Hoa Sa Đéc", "0919111222"),
            ("NCC-GM", "Xưởng Gốm Bát Tràng", "0919333444"),
        ],
        skus: vec![
            (
                "GD-001",
                "Cây Monstera Deliciosa Size M",
                "Cây nội thất",
                "Cây lá xẻ khỏe đẹp đã thuần dưỡng trong nhà, thanh lọc không khí tốt",
                "/images/products/gd-plant.jpg",
                220_000,
                110_000,
                "Chậu",
                14,
            ),
            (
                "GD-002",
                "Chậu Gốm Trắng Minimal 18cm",
                "Chậu & Phụ kiện",
                "Gốm Bát Tràng tráng men mờ tối giản, có lỗ thoát nước và đĩa lót đồng bộ",
                "/images/products/gd-plant.jpg",
                95_000,
                45_000,
                "Chậu",
                32,
            ),
            (
                "GD-003",
                "Đất Trộn Perlite Cao Cấp 5L",
                "Vật tư",
                "Công thức thoáng khí chống úng rễ gồm đá Perlite, vỏ thông và phân trùn quế",
                "/images/products/gd-plant.jpg",
                45_000,
                20_000,
                "Túi",
                54,
            ),
            (
                "GD-004",
                "Phân Bón Hữu Cơ Vi Sinh 500g",
                "Vật tư",
                "Tan chậm không mùi, bổ sung vi sinh giúp cây ra lá mới xanh bóng",
                "/images/products/gd-plant.jpg",
                60_000,
                28_000,
                "Hũ",
                26,
            ),
            (
                "GD-005",
                "Sen Đá Mix Terrarium",
                "Cây để bàn",
                "Tiểu cảnh 3 loại sen đá phối sỏi trắng để bàn làm việc, dễ chăm sóc",
                "/images/products/gd-plant.jpg",
                85_000,
                35_000,
                "Chậu",
                22,
            ),
            (
                "GD-006",
                "Bình Tưới Phun Sương Đồng",
                "Chậu & Phụ kiện",
                "Bình kim loại mạ đồng cổ điển, tia sương mịn chuyên tưới lá cây nội thất",
                "/images/products/gd-plant.jpg",
                140_000,
                75_000,
                "Cái",
                5,
            ),
        ],
        rewards: vec![
            (
                "GD-V50K",
                "Voucher Chăm Cây 50.000đ",
                "Giảm trực tiếp khi mua cây hoặc phụ kiện",
                "VOUCHER",
                50_000,
                500,
                "STANDARD",
                15,
            ),
            (
                "GD-SOIL",
                "Tặng 1 Túi Đất Trộn Cao Cấp",
                "Đổi nhận trực tiếp tại nhà vườn",
                "GIFT",
                0,
                250,
                "STANDARD",
                25,
            ),
            (
                "GD-POT",
                "Chậu Gốm Thủ Công Phiên Bản Giới Hạn",
                "Dành cho hội viên Gold trở lên",
                "GIFT",
                0,
                1_000,
                "GOLD",
                7,
            ),
        ],
    }
}

pub fn all_tenant_specs() -> Vec<TenantSeedSpec> {
    vec![coffee_spec(), green_mart_spec(), garden_spec()]
}
