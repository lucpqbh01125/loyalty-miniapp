-- Primera Visual Workflow Builder Schema (PostgreSQL 16)

-- 1. Expand point_ledger_entries entry_type constraint to allow workflow credit/debit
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
            'EXPIRE',
            'WORKFLOW_CREDIT',
            'WORKFLOW_DEBIT'
        )
    );

-- 2. Extend members with optional birthday & last_order_at for scheduled cohort triggers
ALTER TABLE members
    ADD COLUMN IF NOT EXISTS birth_date DATE,
    ADD COLUMN IF NOT EXISTS last_order_at TIMESTAMPTZ;

-- 3. Multi-tenant Workflows definition table
CREATE TABLE IF NOT EXISTS workflows (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    code VARCHAR(64) NOT NULL,
    name VARCHAR(150) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    trigger_type VARCHAR(60) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'DRAFT'
        CHECK (status IN ('DRAFT', 'ACTIVE', 'PAUSED', 'KILLED')),
    execution_priority INT NOT NULL DEFAULT 50 CHECK (execution_priority BETWEEN 1 AND 100),
    stacking_mode VARCHAR(24) NOT NULL DEFAULT 'STACKABLE'
        CHECK (stacking_mode IN ('STACKABLE', 'EXCLUSIVE_GROUP')),
    exclusivity_group VARCHAR(64),
    re_entry_policy VARCHAR(24) NOT NULL DEFAULT 'ALLOW_ALWAYS'
        CHECK (re_entry_policy IN ('ALLOW_ALWAYS', 'ONCE_PER_MEMBER', 'COOLDOWN_DAYS')),
    cooldown_days INT NOT NULL DEFAULT 0 CHECK (cooldown_days >= 0),
    current_version INT NOT NULL DEFAULT 0 CHECK (current_version >= 0),
    draft_definition JSONB NOT NULL DEFAULT '{}'::jsonb,
    published_definition JSONB,
    total_runs BIGINT NOT NULL DEFAULT 0 CHECK (total_runs >= 0),
    success_runs BIGINT NOT NULL DEFAULT 0 CHECK (success_runs >= 0),
    failed_runs BIGINT NOT NULL DEFAULT 0 CHECK (failed_runs >= 0),
    last_run_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, code)
);

CREATE INDEX IF NOT EXISTS idx_workflows_tenant_trigger_active
    ON workflows (tenant_id, trigger_type, status, execution_priority);

-- 4. Immutable published workflow version snapshots
CREATE TABLE IF NOT EXISTS workflow_versions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    workflow_id UUID NOT NULL REFERENCES workflows(id) ON DELETE CASCADE,
    version_number INT NOT NULL CHECK (version_number >= 1),
    trigger_type VARCHAR(60) NOT NULL,
    definition_json JSONB NOT NULL,
    published_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (workflow_id, version_number)
);

CREATE INDEX IF NOT EXISTS idx_workflow_versions_tenant_wf
    ON workflow_versions (tenant_id, workflow_id, version_number DESC);

-- 5. Workflow Executions, Durable Delay Wakeups & Step Trace Logs
CREATE TABLE IF NOT EXISTS workflow_executions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    workflow_id UUID NOT NULL REFERENCES workflows(id) ON DELETE CASCADE,
    workflow_code VARCHAR(64) NOT NULL,
    workflow_name VARCHAR(150) NOT NULL,
    version_number INT NOT NULL DEFAULT 1,
    member_id UUID REFERENCES members(id) ON DELETE SET NULL,
    member_code VARCHAR(50),
    trigger_type VARCHAR(60) NOT NULL,
    trigger_event_id VARCHAR(140) NOT NULL,
    status VARCHAR(30) NOT NULL DEFAULT 'RUNNING' CHECK (
        status IN (
            'RUNNING',
            'WAITING',
            'COMPLETED',
            'FAILED',
            'SKIPPED_EXCLUSIVITY',
            'SKIPPED_COOLDOWN',
            'CANCELLED'
        )
    ),
    current_node_id VARCHAR(80),
    wake_at TIMESTAMPTZ,
    points_delta BIGINT NOT NULL DEFAULT 0,
    vouchers_issued INT NOT NULL DEFAULT 0,
    notifications_sent INT NOT NULL DEFAULT 0,
    context_json JSONB NOT NULL DEFAULT '{}'::jsonb,
    step_logs_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    error_message TEXT NOT NULL DEFAULT '',
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    finished_at TIMESTAMPTZ,
    UNIQUE (tenant_id, workflow_id, trigger_event_id)
);

CREATE INDEX IF NOT EXISTS idx_wf_exec_tenant_started
    ON workflow_executions (tenant_id, started_at DESC);

CREATE INDEX IF NOT EXISTS idx_wf_exec_waiting_due
    ON workflow_executions (status, wake_at)
    WHERE status = 'WAITING';
