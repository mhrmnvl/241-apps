ALTER TABLE approval_logs ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE approval_steps ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE inventory_categories ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE inventory_conditions ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE inventory_funding_sources ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE inventory_histories ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE inventory_loan_items ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE inventory_locations ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE inventory_statuses ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE inventory_transaction_types ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();

UPDATE approval_logs SET updated_at = created_at;
UPDATE approval_steps SET updated_at = created_at;
UPDATE inventory_categories SET updated_at = created_at;
UPDATE inventory_conditions SET updated_at = created_at;
UPDATE inventory_funding_sources SET updated_at = created_at;
UPDATE inventory_histories SET created_at = changed_at, updated_at = changed_at;
UPDATE inventory_loan_items t SET created_at = p.created_at, updated_at = p.created_at FROM inventory_loans p WHERE p.id = t.loan_id;
UPDATE inventory_locations SET updated_at = created_at;
UPDATE inventory_statuses SET updated_at = created_at;
UPDATE inventory_transaction_types SET updated_at = created_at;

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
