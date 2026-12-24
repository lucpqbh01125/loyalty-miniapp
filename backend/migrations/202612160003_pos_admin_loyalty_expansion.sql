-- Expansion for POS item/bill notes, cash change tracking, and Post-Bill Claim QR
ALTER TABLE pos_bill_items
    ADD COLUMN IF NOT EXISTS note TEXT NOT NULL DEFAULT '';

ALTER TABLE pos_bills
    ADD COLUMN IF NOT EXISTS note TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS cash_received_vnd BIGINT,
    ADD COLUMN IF NOT EXISTS change_due_vnd BIGINT,
    ADD COLUMN IF NOT EXISTS claim_code VARCHAR(40),
    ADD COLUMN IF NOT EXISTS claimable_points BIGINT NOT NULL DEFAULT 0 CHECK (claimable_points >= 0),
    ADD COLUMN IF NOT EXISTS claim_expires_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS claimed_at TIMESTAMPTZ;

CREATE UNIQUE INDEX IF NOT EXISTS uq_pos_bills_claim_code
    ON pos_bills (tenant_id, claim_code)
    WHERE claim_code IS NOT NULL;
