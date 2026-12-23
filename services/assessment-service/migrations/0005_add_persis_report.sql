CREATE TABLE persis_report_settings (
    id SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    subject_mapping JSONB NOT NULL,
    band_descriptions JSONB NOT NULL,
    above_target_min INTEGER NOT NULL DEFAULT 85,
    on_target_min INTEGER NOT NULL DEFAULT 70,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE persis_report_packages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    classroom_id UUID NOT NULL,
    semester_id UUID NOT NULL,
    package_code VARCHAR(32) NOT NULL,
    archive BYTEA NOT NULL,
    uploaded_by_user_id UUID NOT NULL,
    uploaded_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (classroom_id, semester_id)
);
