ALTER TABLE activity_documents ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE counseling_attachments ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE counseling_letter_attachments ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE counseling_letter_subjects ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE incident_evidences ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();

UPDATE activity_documents SET updated_at = created_at;
UPDATE counseling_attachments SET updated_at = created_at;
UPDATE counseling_letter_attachments SET updated_at = created_at;
UPDATE counseling_letter_subjects SET updated_at = created_at;
UPDATE incident_evidences SET updated_at = created_at;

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
