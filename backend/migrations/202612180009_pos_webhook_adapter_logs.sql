-- Primera Loyalty SaaS Platform — Multi-POS Native Webhook Delivery & Payload Logs
CREATE TABLE IF NOT EXISTS pos_webhook_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    connector_id UUID REFERENCES pos_connectors(id) ON DELETE SET NULL,
    connector_code VARCHAR(50) NOT NULL,
    vendor VARCHAR(40) NOT NULL,
    event_type VARCHAR(30) NOT NULL CHECK (event_type IN ('ORDER_PAID', 'ORDER_REFUNDED')),
    external_order_id VARCHAR(100) NOT NULL,
    member_phone VARCHAR(40),
    member_code VARCHAR(50),
    amount_vnd BIGINT NOT NULL DEFAULT 0,
    points_delta BIGINT NOT NULL DEFAULT 0,
    process_status VARCHAR(30) NOT NULL CHECK (process_status IN ('PROCESSED', 'REPLAYED', 'REJECTED')),
    error_message TEXT NOT NULL DEFAULT '',
    raw_payload JSONB NOT NULL,
    normalized_payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_pos_webhook_logs_tenant_created
    ON pos_webhook_logs (tenant_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_pos_webhook_logs_created
    ON pos_webhook_logs (created_at DESC);
