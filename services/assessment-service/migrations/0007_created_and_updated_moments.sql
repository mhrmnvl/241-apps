ALTER TABLE assessment_items ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE assessment_weights ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE attendances ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE cocurricular_teachers ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE rdm_pushes ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE rdm_settings ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE report_card_subjects ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE score_submissions ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();

UPDATE cocurricular_teachers SET updated_at = created_at;
UPDATE rdm_pushes SET updated_at = created_at;
UPDATE rdm_settings SET created_at = updated_at;
UPDATE report_card_subjects t SET created_at = p.created_at, updated_at = p.created_at FROM report_cards p WHERE p.id = t.report_card_id;
UPDATE score_submissions SET created_at = submitted_at, updated_at = submitted_at;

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
