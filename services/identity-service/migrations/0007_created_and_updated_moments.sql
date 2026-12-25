ALTER TABLE addresses ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE audit_logs ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE blood_types ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE file_categories ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE files ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE oauth_accounts ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE password_reset_tokens ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE profiles ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE religions ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE school_unit_social_medias ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE school_unit_types ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE school_units ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE social_medias ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE sso_authorization_codes ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();

UPDATE audit_logs SET updated_at = created_at;
UPDATE files SET updated_at = created_at;
UPDATE oauth_accounts SET updated_at = created_at;
UPDATE password_reset_tokens SET updated_at = created_at;
UPDATE profiles t SET created_at = p.created_at, updated_at = p.created_at FROM users p WHERE p.id = t.user_id;
UPDATE sso_authorization_codes SET updated_at = created_at;
UPDATE addresses t SET created_at = p.created_at, updated_at = p.created_at FROM profiles p WHERE p.id = t.profile_id;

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
