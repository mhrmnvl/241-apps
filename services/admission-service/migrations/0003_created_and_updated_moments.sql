ALTER TABLE admission_achievements ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE admission_document_types ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE admission_landing_images ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE admission_nis_locks ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE admission_notifications ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE admission_scholarships ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE files ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();

UPDATE admission_achievements SET updated_at = created_at;
UPDATE admission_landing_images SET updated_at = created_at;
UPDATE admission_nis_locks SET created_at = locked_at, updated_at = locked_at;
UPDATE admission_notifications SET updated_at = created_at;
UPDATE admission_scholarships SET updated_at = created_at;
UPDATE files SET updated_at = created_at;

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
