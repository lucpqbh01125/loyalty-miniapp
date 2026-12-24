-- Primera Loyalty SaaS Platform — Platform Control Plane & Multi-POS Hub
-- 1. Extend tenants with Platform Governance & B2B Contract controls
ALTER TABLE tenants
    ADD COLUMN IF NOT EXISTS max_stores_override INT CHECK (max_stores_override IS NULL OR max_stores_override > 0),
    ADD COLUMN IF NOT EXISTS open_api_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN IF NOT EXISTS contract_note TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS contact_email VARCHAR(150) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS expires_at TIMESTAMPTZ;

-- 2. Multi-POS Vendor-Agnostic Integration Connectors
CREATE TABLE IF NOT EXISTS pos_connectors (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    connector_code VARCHAR(50) NOT NULL,
    vendor VARCHAR(40) NOT NULL CHECK (
        vendor IN ('KIOTVIET', 'SAPO', 'HARAVAN', 'IPOS', 'POSAPP', 'CUKCUK', 'POS365', 'CUSTOM_API')
    ),
    display_name VARCHAR(150) NOT NULL,
    store_id UUID REFERENCES stores(id) ON DELETE SET NULL,
    webhook_secret_preview VARCHAR(40) NOT NULL,
    sync_bills BOOLEAN NOT NULL DEFAULT TRUE,
    sync_refunds BOOLEAN NOT NULL DEFAULT TRUE,
    sync_members BOOLEAN NOT NULL DEFAULT TRUE,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    total_synced_orders BIGINT NOT NULL DEFAULT 0 CHECK (total_synced_orders >= 0),
    last_synced_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, connector_code)
);

CREATE INDEX IF NOT EXISTS idx_pos_connectors_tenant
    ON pos_connectors (tenant_id, is_active);

-- 3. Seed default Multi-POS connectors (KiotViet + Sapo) for existing Business/Enterprise tenants
INSERT INTO pos_connectors (
    tenant_id,
    connector_code,
    vendor,
    display_name,
    store_id,
    webhook_secret_preview,
    sync_bills,
    sync_refunds,
    sync_members,
    is_active
)
SELECT
    t.id,
    CONCAT(UPPER(t.code), '-KIOTVIET-01'),
    'KIOTVIET',
    CONCAT(t.name, ' - KiotViet POS'),
    (SELECT s.id FROM stores s WHERE s.tenant_id = t.id AND s.is_active = TRUE ORDER BY s.created_at ASC LIMIT 1),
    CONCAT('whsec_kv_', LOWER(SUBSTRING(t.code FROM 1 FOR 4)), '••••'),
    TRUE,
    TRUE,
    TRUE,
    TRUE
FROM tenants t
WHERE t.saas_plan <> 'BASIC'
ON CONFLICT (tenant_id, connector_code) DO NOTHING;

INSERT INTO pos_connectors (
    tenant_id,
    connector_code,
    vendor,
    display_name,
    store_id,
    webhook_secret_preview,
    sync_bills,
    sync_refunds,
    sync_members,
    is_active
)
SELECT
    t.id,
    CONCAT(UPPER(t.code), '-SAPO-01'),
    'SAPO',
    CONCAT(t.name, ' - Sapo Omnichannel'),
    (SELECT s.id FROM stores s WHERE s.tenant_id = t.id AND s.is_active = TRUE ORDER BY s.created_at ASC LIMIT 1),
    CONCAT('whsec_sp_', LOWER(SUBSTRING(t.code FROM 1 FOR 4)), '••••'),
    TRUE,
    TRUE,
    TRUE,
    TRUE
FROM tenants t
WHERE t.saas_plan <> 'BASIC'
ON CONFLICT (tenant_id, connector_code) DO NOTHING;
