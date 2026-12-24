-- Primera Loyalty SaaS Platform — Core Multi-Tenant Schema (PostgreSQL 16)
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- 1. Tenants (Multi-tenant White-label SaaS)
CREATE TABLE IF NOT EXISTS tenants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(50) UNIQUE NOT NULL,
    name VARCHAR(150) NOT NULL,
    saas_plan VARCHAR(20) NOT NULL CHECK (saas_plan IN ('BASIC', 'BUSINESS', 'ENTERPRISE')),
    whitelabel_config JSONB NOT NULL DEFAULT '{}'::jsonb,
    api_key_hash VARCHAR(128) NOT NULL,
    api_key_preview VARCHAR(32) NOT NULL,
    demo_api_key VARCHAR(120),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 2. Stores (Branches per Tenant)
CREATE TABLE IF NOT EXISTS stores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    code VARCHAR(50) NOT NULL,
    name VARCHAR(150) NOT NULL,
    address TEXT NOT NULL DEFAULT '',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, code)
);
CREATE INDEX IF NOT EXISTS idx_stores_tenant ON stores (tenant_id);

-- 3. Staff Users (STAFF_POS / MERCHANT_ADMIN)
CREATE TABLE IF NOT EXISTS staff_users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    store_id UUID REFERENCES stores(id) ON DELETE SET NULL,
    username VARCHAR(80) NOT NULL,
    full_name VARCHAR(150) NOT NULL,
    role VARCHAR(30) NOT NULL CHECK (role IN ('STAFF_POS', 'MERCHANT_ADMIN')),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, username)
);
CREATE INDEX IF NOT EXISTS idx_staff_users_tenant ON staff_users (tenant_id);

-- 4. Members (Tenant-scoped Customer Profiles + Zalo Identity + Consent)
CREATE TABLE IF NOT EXISTS members (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    member_code VARCHAR(50) NOT NULL,
    zalo_user_id VARCHAR(100),
    zalo_name VARCHAR(150),
    avatar_url TEXT,
    phone VARCHAR(30),
    full_name VARCHAR(150) NOT NULL,
    tier VARCHAR(20) NOT NULL DEFAULT 'STANDARD' CHECK (tier IN ('STANDARD', 'GOLD', 'DIAMOND')),
    available_points BIGINT NOT NULL DEFAULT 0 CHECK (available_points >= 0),
    locked_points BIGINT NOT NULL DEFAULT 0 CHECK (locked_points >= 0),
    lifetime_points BIGINT NOT NULL DEFAULT 0 CHECK (lifetime_points >= 0),
    total_spent_vnd BIGINT NOT NULL DEFAULT 0 CHECK (total_spent_vnd >= 0),
    consent_accepted_at TIMESTAMPTZ,
    merged_into_member_id UUID REFERENCES members(id),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, member_code)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_members_tenant_phone
    ON members (tenant_id, phone)
    WHERE phone IS NOT NULL AND merged_into_member_id IS NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uq_members_tenant_zalo
    ON members (tenant_id, zalo_user_id)
    WHERE zalo_user_id IS NOT NULL AND merged_into_member_id IS NULL;
CREATE INDEX IF NOT EXISTS idx_members_tenant_tier ON members (tenant_id, tier);

-- 5. Loyalty Rules (Versioned Rule Engine Configuration)
CREATE TABLE IF NOT EXISTS loyalty_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    version INT NOT NULL,
    vnd_per_point BIGINT NOT NULL CHECK (vnd_per_point > 0),
    tier_multipliers JSONB NOT NULL,
    tier_thresholds JSONB NOT NULL,
    rounding_mode VARCHAR(10) NOT NULL DEFAULT 'ROUND' CHECK (rounding_mode IN ('FLOOR', 'ROUND', 'CEIL')),
    max_points_per_bill BIGINT,
    point_expiry_days INT NOT NULL DEFAULT 365 CHECK (point_expiry_days > 0),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, version)
);
CREATE INDEX IF NOT EXISTS idx_loyalty_rules_active ON loyalty_rules (tenant_id, is_active);

-- 6. Campaigns (Welcome Bonus, Point Multiplier, Targeted Voucher)
CREATE TABLE IF NOT EXISTS campaigns (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    code VARCHAR(50) NOT NULL,
    name VARCHAR(150) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    campaign_type VARCHAR(30) NOT NULL CHECK (campaign_type IN ('WELCOME_BONUS', 'POINT_MULTIPLIER', 'TARGETED_VOUCHER')),
    multiplier NUMERIC(6, 2) NOT NULL DEFAULT 1.00,
    bonus_points BIGINT NOT NULL DEFAULT 0,
    conditions JSONB NOT NULL DEFAULT '{}'::jsonb,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    starts_at TIMESTAMPTZ,
    ends_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, code)
);
CREATE INDEX IF NOT EXISTS idx_campaigns_tenant_active ON campaigns (tenant_id, is_active, campaign_type);

-- 7. Immutable Point Ledger (Append-Only; Protected by Trigger in Migration 0002)
CREATE TABLE IF NOT EXISTS point_ledger_entries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    member_id UUID NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    entry_type VARCHAR(30) NOT NULL CHECK (
        entry_type IN (
            'EARN_BILL',
            'WELCOME_BONUS',
            'REDEEM_LOCK',
            'REDEEM_COMMIT',
            'REDEEM_RELEASE',
            'REFUND_COMPENSATE',
            'MANUAL_ADJUST',
            'EXPIRE'
        )
    ),
    points_delta BIGINT NOT NULL,
    locked_delta BIGINT NOT NULL DEFAULT 0,
    balance_after BIGINT NOT NULL CHECK (balance_after >= 0),
    locked_after BIGINT NOT NULL DEFAULT 0 CHECK (locked_after >= 0),
    ref_type VARCHAR(50) NOT NULL,
    ref_id VARCHAR(100) NOT NULL,
    rule_version INT,
    calculation_trace JSONB,
    idempotency_key VARCHAR(120),
    reason TEXT NOT NULL DEFAULT '',
    actor_role VARCHAR(30) NOT NULL,
    actor_id VARCHAR(100) NOT NULL DEFAULT 'SYSTEM',
    expires_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_ledger_tenant_idempotency
    ON point_ledger_entries (tenant_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_ledger_tenant_member_created
    ON point_ledger_entries (tenant_id, member_id, created_at DESC, id DESC);
CREATE INDEX IF NOT EXISTS idx_ledger_tenant_created
    ON point_ledger_entries (tenant_id, created_at DESC);

-- 8. Rewards & Vouchers Catalog
CREATE TABLE IF NOT EXISTS rewards (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    code VARCHAR(50) NOT NULL,
    name VARCHAR(150) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    reward_type VARCHAR(20) NOT NULL CHECK (reward_type IN ('VOUCHER', 'GIFT')),
    discount_vnd BIGINT NOT NULL DEFAULT 0 CHECK (discount_vnd >= 0),
    points_cost BIGINT NOT NULL CHECK (points_cost > 0),
    min_tier VARCHAR(20) NOT NULL DEFAULT 'STANDARD' CHECK (min_tier IN ('STANDARD', 'GOLD', 'DIAMOND')),
    stock_total INT NOT NULL CHECK (stock_total >= 0),
    stock_reserved INT NOT NULL DEFAULT 0 CHECK (stock_reserved >= 0 AND stock_reserved <= stock_total),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, code)
);
CREATE INDEX IF NOT EXISTS idx_rewards_tenant_active ON rewards (tenant_id, is_active);

-- 9. Redemptions (4-Step Safe Redemption State Machine)
CREATE TABLE IF NOT EXISTS redemptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    member_id UUID NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    reward_id UUID NOT NULL REFERENCES rewards(id) ON DELETE CASCADE,
    one_time_code VARCHAR(40) UNIQUE NOT NULL,
    points_locked BIGINT NOT NULL CHECK (points_locked > 0),
    status VARCHAR(20) NOT NULL CHECK (status IN ('RESERVED', 'CONFIRMED', 'CANCELLED', 'EXPIRED')),
    expires_at TIMESTAMPTZ NOT NULL,
    confirmed_at TIMESTAMPTZ,
    confirmed_store_id UUID REFERENCES stores(id) ON DELETE SET NULL,
    used_in_bill_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_redemptions_tenant_status_exp
    ON redemptions (tenant_id, status, expires_at);
CREATE INDEX IF NOT EXISTS idx_redemptions_member
    ON redemptions (tenant_id, member_id, created_at DESC);

-- 10. Suppliers (Mini POS Inventory)
CREATE TABLE IF NOT EXISTS suppliers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    code VARCHAR(50) NOT NULL,
    name VARCHAR(150) NOT NULL,
    phone VARCHAR(30) NOT NULL DEFAULT '',
    address TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, code)
);
CREATE INDEX IF NOT EXISTS idx_suppliers_tenant ON suppliers (tenant_id);

-- 11. SKUs (Products)
CREATE TABLE IF NOT EXISTS skus (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    sku_code VARCHAR(50) NOT NULL,
    barcode VARCHAR(60) NOT NULL DEFAULT '',
    name VARCHAR(150) NOT NULL,
    category VARCHAR(80) NOT NULL,
    sale_price_vnd BIGINT NOT NULL CHECK (sale_price_vnd >= 0),
    cost_price_vnd BIGINT NOT NULL DEFAULT 0 CHECK (cost_price_vnd >= 0),
    unit VARCHAR(30) NOT NULL DEFAULT 'Món',
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, sku_code)
);
CREATE INDEX IF NOT EXISTS idx_skus_tenant ON skus (tenant_id, is_active);

-- 12. Store Inventories & Stock-In Receipts
CREATE TABLE IF NOT EXISTS store_inventories (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    store_id UUID NOT NULL REFERENCES stores(id) ON DELETE CASCADE,
    sku_id UUID NOT NULL REFERENCES skus(id) ON DELETE CASCADE,
    quantity INT NOT NULL DEFAULT 0 CHECK (quantity >= 0),
    low_stock_threshold INT NOT NULL DEFAULT 10 CHECK (low_stock_threshold >= 0),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (store_id, sku_id)
);
CREATE INDEX IF NOT EXISTS idx_store_inv_tenant_store ON store_inventories (tenant_id, store_id);

CREATE TABLE IF NOT EXISTS stock_in_receipts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    store_id UUID NOT NULL REFERENCES stores(id) ON DELETE CASCADE,
    supplier_id UUID NOT NULL REFERENCES suppliers(id) ON DELETE RESTRICT,
    sku_id UUID NOT NULL REFERENCES skus(id) ON DELETE RESTRICT,
    quantity INT NOT NULL CHECK (quantity > 0),
    unit_cost_vnd BIGINT NOT NULL CHECK (unit_cost_vnd >= 0),
    total_cost_vnd BIGINT NOT NULL CHECK (total_cost_vnd >= 0),
    note TEXT NOT NULL DEFAULT '',
    created_by VARCHAR(100) NOT NULL DEFAULT 'STAFF_POS',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_stock_in_tenant ON stock_in_receipts (tenant_id, created_at DESC);

-- 13. POS Bills & Bill Items
CREATE TABLE IF NOT EXISTS pos_bills (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    store_id UUID NOT NULL REFERENCES stores(id) ON DELETE CASCADE,
    bill_number VARCHAR(50) NOT NULL,
    member_id UUID REFERENCES members(id) ON DELETE SET NULL,
    subtotal_vnd BIGINT NOT NULL CHECK (subtotal_vnd >= 0),
    discount_vnd BIGINT NOT NULL DEFAULT 0 CHECK (discount_vnd >= 0),
    total_vnd BIGINT NOT NULL CHECK (total_vnd >= 0),
    payment_method VARCHAR(30) NOT NULL DEFAULT 'CASH',
    points_earned BIGINT NOT NULL DEFAULT 0,
    redemption_id UUID REFERENCES redemptions(id) ON DELETE SET NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'COMPLETED' CHECK (status IN ('COMPLETED', 'REFUNDED')),
    refund_reason TEXT,
    refunded_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, bill_number)
);
CREATE INDEX IF NOT EXISTS idx_pos_bills_tenant_store ON pos_bills (tenant_id, store_id, created_at DESC);

CREATE TABLE IF NOT EXISTS pos_bill_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    bill_id UUID NOT NULL REFERENCES pos_bills(id) ON DELETE CASCADE,
    sku_id UUID REFERENCES skus(id) ON DELETE SET NULL,
    sku_name VARCHAR(150) NOT NULL,
    quantity INT NOT NULL CHECK (quantity > 0),
    unit_price_vnd BIGINT NOT NULL CHECK (unit_price_vnd >= 0),
    line_total_vnd BIGINT NOT NULL CHECK (line_total_vnd >= 0)
);
CREATE INDEX IF NOT EXISTS idx_pos_bill_items_bill ON pos_bill_items (bill_id);

-- 14. Idempotency Records (Open API v1) & Audit Logs
CREATE TABLE IF NOT EXISTS idempotency_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    idempotency_key VARCHAR(120) NOT NULL,
    endpoint VARCHAR(120) NOT NULL,
    request_hash VARCHAR(128) NOT NULL,
    status_code INT NOT NULL,
    response_body JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, idempotency_key)
);

CREATE TABLE IF NOT EXISTS audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    actor_role VARCHAR(30) NOT NULL,
    actor_id VARCHAR(100) NOT NULL DEFAULT 'SYSTEM',
    action VARCHAR(80) NOT NULL,
    entity_type VARCHAR(60) NOT NULL,
    entity_id VARCHAR(100) NOT NULL,
    reason TEXT NOT NULL DEFAULT '',
    before_json JSONB,
    after_json JSONB,
    ip_address VARCHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_audit_logs_tenant_created ON audit_logs (tenant_id, created_at DESC);
