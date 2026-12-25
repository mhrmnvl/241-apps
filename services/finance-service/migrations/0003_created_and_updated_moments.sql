ALTER TABLE cashier_deposit_items ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE document_sequences ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE finance_proof_files ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE journal_entries ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE journal_lines ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE student_bill_adjustments ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE student_payment_allocations ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE transfer_confirmation_items ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();

UPDATE cashier_deposit_items SET updated_at = created_at;
UPDATE document_sequences SET created_at = updated_at;
UPDATE finance_proof_files SET updated_at = created_at;
UPDATE journal_entries SET updated_at = created_at;
UPDATE journal_lines t SET created_at = p.created_at, updated_at = p.created_at FROM journal_entries p WHERE p.id = t.journal_entry_id;
UPDATE student_bill_adjustments SET updated_at = created_at;
UPDATE student_payment_allocations SET updated_at = created_at;
UPDATE transfer_confirmation_items SET updated_at = created_at;

CREATE FUNCTION set_updated_at() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END
$$;

DO $$
DECLARE
    changed regclass;
BEGIN
    FOR changed IN
        SELECT c.oid::regclass
        FROM pg_class c
        JOIN pg_attribute a ON a.attrelid = c.oid AND a.attname = 'updated_at' AND NOT a.attisdropped
        WHERE c.relkind = 'r' AND c.relnamespace = 'public'::regnamespace
    LOOP
        EXECUTE format(
            'CREATE TRIGGER set_updated_at BEFORE UPDATE ON %s FOR EACH ROW
             WHEN (NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at)
             EXECUTE FUNCTION set_updated_at()',
            changed
        );
    END LOOP;
END
$$;
