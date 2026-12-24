-- Expansion: SePay/VietQR Payments, Gamified Missions & Referrals, SKU Bonus Points, and POS Shifts

-- 1. Expand point_ledger_entries entry_type constraint (DDL only; immutable rows untouched)
ALTER TABLE point_ledger_entries
    DROP CONSTRAINT IF EXISTS point_ledger_entries_entry_type_check;

ALTER TABLE point_ledger_entries
    ADD CONSTRAINT point_ledger_entries_entry_type_check CHECK (
        entry_type IN (
            'EARN_BILL',
            'WELCOME_BONUS',
            'MISSION_REWARD',
            'REFERRAL_BONUS',
            'REDEEM_LOCK',
            'REDEEM_COMMIT',
            'REDEEM_RELEASE',
            'REFUND_COMPENSATE',
            'MANUAL_ADJUST',
            'EXPIRE'
        )
    );

-- 2. SKU Promo Bonus Points (LC-02) & Member Referral Lineage (LC-05)
ALTER TABLE skus
    ADD COLUMN IF NOT EXISTS bonus_points INT NOT NULL DEFAULT 0 CHECK (bonus_points >= 0);

UPDATE skus
SET bonus_points = 5
WHERE bonus_points = 0
  AND sku_code IN ('CF-004', 'CF-006', 'GM-001', 'GM-004', 'GD-001', 'GD-003');

ALTER TABLE members
    ADD COLUMN IF NOT EXISTS referred_by_member_id UUID REFERENCES members(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_members_referred_by
    ON members (tenant_id, referred_by_member_id)
    WHERE referred_by_member_id IS NOT NULL;

-- 3. SePay / VietQR Dynamic Payment Gateway Config, Checkouts & IPN Logs
CREATE TABLE IF NOT EXISTS tenant_payment_configs (
    tenant_id UUID PRIMARY KEY REFERENCES tenants(id) ON DELETE CASCADE,
    bank_code VARCHAR(20) NOT NULL DEFAULT 'MB',
    bank_bin VARCHAR(12) NOT NULL DEFAULT '970422',
    account_number VARCHAR(40) NOT NULL DEFAULT '0384398004',
    account_holder VARCHAR(150) NOT NULL DEFAULT 'CONG TY PRIMERA LOYALTY',
    transfer_prefix VARCHAR(20) NOT NULL DEFAULT 'PRM',
    webhook_secret_key VARCHAR(120) NOT NULL DEFAULT 'sepay_live_secret_2026',
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS payment_checkouts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    store_id UUID NOT NULL REFERENCES stores(id) ON DELETE CASCADE,
    checkout_code VARCHAR(40) NOT NULL,
    bank_code VARCHAR(20) NOT NULL,
    bank_bin VARCHAR(12) NOT NULL,
    account_number VARCHAR(40) NOT NULL,
    account_holder VARCHAR(150) NOT NULL,
    amount_vnd BIGINT NOT NULL CHECK (amount_vnd >= 0),
    transfer_content VARCHAR(120) NOT NULL,
    qr_payload TEXT NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'PAID', 'EXPIRED', 'CANCELLED')),
    bill_payload JSONB NOT NULL,
    bill_id UUID REFERENCES pos_bills(id) ON DELETE SET NULL,
    bill_number VARCHAR(50),
    sepay_tx_id VARCHAR(100),
    paid_at TIMESTAMPTZ,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, checkout_code),
    UNIQUE (tenant_id, transfer_content)
);
CREATE INDEX IF NOT EXISTS idx_payment_checkouts_tenant_status
    ON payment_checkouts (tenant_id, status, created_at DESC);

CREATE TABLE IF NOT EXISTS sepay_webhook_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    sepay_tx_id VARCHAR(100) NOT NULL,
    gateway VARCHAR(40) NOT NULL DEFAULT 'MB',
    transfer_content VARCHAR(200) NOT NULL,
    amount_vnd BIGINT NOT NULL,
    matched_checkout_id UUID REFERENCES payment_checkouts(id) ON DELETE SET NULL,
    matched_bill_number VARCHAR(50),
    process_status VARCHAR(30) NOT NULL,
    raw_payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, sepay_tx_id)
);
CREATE INDEX IF NOT EXISTS idx_sepay_webhook_logs_tenant_created
    ON sepay_webhook_logs (tenant_id, created_at DESC);

INSERT INTO tenant_payment_configs (
    tenant_id, bank_code, bank_bin, account_number, account_holder, transfer_prefix, webhook_secret_key
)
SELECT
    id,
    'MB',
    '970422',
    '0384398004',
    UPPER(COALESCE(NULLIF(TRIM(REGEXP_REPLACE(name, '[^A-Za-z0-9 ]', '', 'g')), ''), 'PRIMERA LOYALTY')),
    'PRM',
    CONCAT('sepay_', LOWER(code), '_secret_2026')
FROM tenants
ON CONFLICT (tenant_id) DO NOTHING;

-- 4. Gamified Loyalty Missions & Daily Streak Check-Ins
CREATE TABLE IF NOT EXISTS loyalty_missions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    code VARCHAR(50) NOT NULL,
    name VARCHAR(150) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    mission_type VARCHAR(30) NOT NULL CHECK (
        mission_type IN (
            'DAILY_CHECKIN',
            'COMPLETE_PROFILE',
            'FIRST_POS_BILL',
            'FIRST_REWARD_REDEEM',
            'REFER_FRIEND',
            'CUSTOM_ACTION'
        )
    ),
    reward_points BIGINT NOT NULL CHECK (reward_points > 0),
    max_claims_per_member INT NOT NULL DEFAULT 1 CHECK (max_claims_per_member >= 0),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, code)
);
CREATE INDEX IF NOT EXISTS idx_loyalty_missions_tenant_active
    ON loyalty_missions (tenant_id, is_active);

CREATE TABLE IF NOT EXISTS member_checkins (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    member_id UUID NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    checkin_date DATE NOT NULL,
    streak_days INT NOT NULL DEFAULT 1 CHECK (streak_days >= 1),
    points_awarded BIGINT NOT NULL CHECK (points_awarded >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, member_id, checkin_date)
);
CREATE INDEX IF NOT EXISTS idx_member_checkins_member_date
    ON member_checkins (tenant_id, member_id, checkin_date DESC);

CREATE TABLE IF NOT EXISTS member_mission_claims (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    member_id UUID NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    mission_id UUID NOT NULL REFERENCES loyalty_missions(id) ON DELETE CASCADE,
    claim_key VARCHAR(120) NOT NULL,
    points_awarded BIGINT NOT NULL CHECK (points_awarded > 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, member_id, claim_key)
);
CREATE INDEX IF NOT EXISTS idx_member_mission_claims_member
    ON member_mission_claims (tenant_id, member_id, mission_id);

INSERT INTO loyalty_missions (tenant_id, code, name, description, mission_type, reward_points, max_claims_per_member, is_active)
SELECT t.id, m.code, m.name, m.description, m.mission_type, m.reward_points, m.max_claims, TRUE
FROM tenants t
CROSS JOIN (
    VALUES
        ('COMPLETE_PROFILE', 'Hoàn thiện hồ sơ hội viên', 'Cập nhật đầy đủ họ tên và số điện thoại liên hệ trên thẻ thành viên.', 'COMPLETE_PROFILE', 25, 1),
        ('FIRST_POS_BILL', 'Đơn hàng đầu tiên tại quầy', 'Hoàn tất ít nhất 1 hóa đơn mua hàng tích điểm tại cửa hàng.', 'FIRST_POS_BILL', 30, 1),
        ('FIRST_REWARD_REDEEM', 'Trải nghiệm đổi ưu đãi', 'Đổi thành công voucher hoặc quà tặng đầu tiên trong kho ưu đãi.', 'FIRST_REWARD_REDEEM', 20, 1),
        ('REFER_FRIEND', 'Giới thiệu bạn bè nhận thưởng', 'Chia sẻ mã hội viên của bạn để nhận +40 điểm mỗi lượt giới thiệu thành công.', 'REFER_FRIEND', 40, 5),
        ('ZALO_OA_FOLLOW', 'Quan tâm Zalo OA thương hiệu', 'Nhấn xác nhận theo dõi Zalo OA để nhận ưu đãi bí mật hàng tuần.', 'CUSTOM_ACTION', 15, 1)
) AS m(code, name, description, mission_type, reward_points, max_claims)
ON CONFLICT (tenant_id, code) DO NOTHING;

-- 5. POS Cashier Shift Management
CREATE TABLE IF NOT EXISTS pos_shifts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    store_id UUID NOT NULL REFERENCES stores(id) ON DELETE CASCADE,
    shift_code VARCHAR(40) NOT NULL,
    cashier_name VARCHAR(150) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'OPEN' CHECK (status IN ('OPEN', 'CLOSED')),
    opening_cash_vnd BIGINT NOT NULL DEFAULT 0 CHECK (opening_cash_vnd >= 0),
    closing_cash_expected_vnd BIGINT,
    closing_cash_counted_vnd BIGINT,
    cash_discrepancy_vnd BIGINT,
    cash_sales_vnd BIGINT NOT NULL DEFAULT 0,
    qr_sales_vnd BIGINT NOT NULL DEFAULT 0,
    refund_total_vnd BIGINT NOT NULL DEFAULT 0,
    bills_count INT NOT NULL DEFAULT 0,
    points_issued BIGINT NOT NULL DEFAULT 0,
    note TEXT NOT NULL DEFAULT '',
    opened_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    closed_at TIMESTAMPTZ,
    UNIQUE (tenant_id, shift_code)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_pos_shifts_one_open_per_store
    ON pos_shifts (tenant_id, store_id)
    WHERE status = 'OPEN';
CREATE INDEX IF NOT EXISTS idx_pos_shifts_tenant_store_opened
    ON pos_shifts (tenant_id, store_id, opened_at DESC);
