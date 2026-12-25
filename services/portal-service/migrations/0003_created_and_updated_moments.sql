ALTER TABLE file_categories ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE files ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE portal_gallery_photos ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE portal_media_usages ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE portal_page_slug_history ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE portal_post_slug_history ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE portal_tags ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();

UPDATE files SET updated_at = created_at;
UPDATE portal_gallery_photos SET updated_at = created_at;
UPDATE portal_media_usages SET updated_at = created_at;
UPDATE portal_page_slug_history SET updated_at = created_at;
UPDATE portal_post_slug_history SET updated_at = created_at;
UPDATE portal_tags SET updated_at = created_at;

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
