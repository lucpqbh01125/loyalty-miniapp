-- Migration: Miniapp Ordering, Nearest Store Locator, and Admin Business Config

-- 1. Extend stores with coordinates, open_hours, and phone for Store Locator & Pickup
ALTER TABLE stores
    ADD COLUMN IF NOT EXISTS latitude DOUBLE PRECISION,
    ADD COLUMN IF NOT EXISTS longitude DOUBLE PRECISION,
    ADD COLUMN IF NOT EXISTS open_hours VARCHAR(100) DEFAULT '08:00 - 22:00',
    ADD COLUMN IF NOT EXISTS phone VARCHAR(32);

-- 2. Tenant Miniapp Business Configuration (Feature Flags & Rules)
CREATE TABLE IF NOT EXISTS tenant_app_configs (
    tenant_id UUID PRIMARY KEY REFERENCES tenants(id) ON DELETE CASCADE,
    enable_ordering BOOLEAN NOT NULL DEFAULT TRUE,
    enable_delivery BOOLEAN NOT NULL DEFAULT TRUE,
    enable_pickup BOOLEAN NOT NULL DEFAULT TRUE,
    enable_store_locator BOOLEAN NOT NULL DEFAULT TRUE,
    enable_loyalty_checkout BOOLEAN NOT NULL DEFAULT TRUE,
    delivery_fee_default NUMERIC(12, 2) NOT NULL DEFAULT 15000,
    free_delivery_threshold NUMERIC(12, 2) DEFAULT 200000,
    max_delivery_radius_km DOUBLE PRECISION NOT NULL DEFAULT 15.0,
    min_order_amount NUMERIC(12, 2) NOT NULL DEFAULT 0,
    payment_methods JSONB NOT NULL DEFAULT '["COD", "BANK_TRANSFER"]'::jsonb,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3. Online Orders (Delivery & Pickup)
CREATE TABLE IF NOT EXISTS orders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    order_code VARCHAR(32) NOT NULL,
    member_id UUID NOT NULL REFERENCES members(id) ON DELETE CASCADE,
    store_id UUID NOT NULL REFERENCES stores(id),
    fulfillment_type VARCHAR(16) NOT NULL CHECK (fulfillment_type IN ('DELIVERY', 'PICKUP')),
    status VARCHAR(24) NOT NULL DEFAULT 'PENDING' CHECK (
        status IN ('PENDING', 'CONFIRMED', 'PREPARING', 'READY', 'DELIVERING', 'COMPLETED', 'CANCELLED')
    ),
    subtotal NUMERIC(12, 2) NOT NULL DEFAULT 0,
    delivery_fee NUMERIC(12, 2) NOT NULL DEFAULT 0,
    discount_amount NUMERIC(12, 2) NOT NULL DEFAULT 0,
    points_redeemed INT NOT NULL DEFAULT 0,
    total_amount NUMERIC(12, 2) NOT NULL DEFAULT 0,
    payment_method VARCHAR(32) NOT NULL DEFAULT 'COD',
    payment_status VARCHAR(24) NOT NULL DEFAULT 'UNPAID',
    delivery_address TEXT,
    delivery_lat DOUBLE PRECISION,
    delivery_lng DOUBLE PRECISION,
    recipient_name VARCHAR(120),
    recipient_phone VARCHAR(32),
    pickup_time_slot VARCHAR(64),
    pickup_code VARCHAR(16),
    note TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, order_code)
);

CREATE INDEX IF NOT EXISTS idx_orders_tenant_created ON orders (tenant_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_orders_member ON orders (member_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_orders_store_status ON orders (store_id, status);

-- 4. Order Line Items
CREATE TABLE IF NOT EXISTS order_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    sku_id UUID NOT NULL REFERENCES skus(id),
    sku_code VARCHAR(64) NOT NULL,
    sku_name VARCHAR(255) NOT NULL,
    quantity INT NOT NULL CHECK (quantity > 0),
    unit_price NUMERIC(12, 2) NOT NULL,
    line_total NUMERIC(12, 2) NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_order_items_order ON order_items (order_id);
