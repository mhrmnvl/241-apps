CREATE TABLE persis_report_settings (
    id smallint PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    subject_mapping jsonb NOT NULL,
    band_descriptions jsonb NOT NULL,
    above_target_min integer NOT NULL DEFAULT 85,
    on_target_min integer NOT NULL DEFAULT 70,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE persis_report_packages (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    classroom_id uuid NOT NULL,
    semester_id uuid NOT NULL,
    package_code varchar(32) NOT NULL,
    archive bytea NOT NULL,
    uploaded_by_id uuid NOT NULL,
    uploaded_at timestamptz NOT NULL DEFAULT now(),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (classroom_id, semester_id)
);

CREATE TRIGGER set_updated_at BEFORE UPDATE ON persis_report_settings FOR EACH ROW
    WHEN (NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at)
    EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER set_updated_at BEFORE UPDATE ON persis_report_packages FOR EACH ROW
    WHEN (NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at)
    EXECUTE FUNCTION set_updated_at();
