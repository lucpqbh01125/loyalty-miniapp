-- Enforce Immutable Point Ledger at PostgreSQL Database Level
CREATE OR REPLACE FUNCTION prevent_ledger_mutation()
RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'UPDATE' THEN
        RAISE EXCEPTION 'Immutable Point Ledger: UPDATE is strictly forbidden on point_ledger_entries';
    END IF;

    IF TG_OP = 'DELETE' THEN
        IF current_setting('primera.allow_demo_reset', true) = 'true' THEN
            RETURN OLD;
        END IF;
        RAISE EXCEPTION 'Immutable Point Ledger: DELETE is strictly forbidden on point_ledger_entries';
    END IF;

    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_prevent_ledger_mutation ON point_ledger_entries;
CREATE TRIGGER trg_prevent_ledger_mutation
BEFORE UPDATE OR DELETE ON point_ledger_entries
FOR EACH ROW
EXECUTE FUNCTION prevent_ledger_mutation();
