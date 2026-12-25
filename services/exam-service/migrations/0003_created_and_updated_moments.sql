ALTER TABLE exam_access_attempts ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_activity_audit_logs ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_attendance_files ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_files ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_offline_results ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_package_items ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(), ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_package_reviews ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_room_field_notes ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_room_report_absences ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_room_seats ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_room_supervisors ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_schedule_participants ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_session_audit_logs ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE exam_session_events ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
ALTER TABLE question_versions ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();

UPDATE exam_access_attempts SET created_at = updated_at;
UPDATE exam_activity_audit_logs SET created_at = at, updated_at = at;
UPDATE exam_attendance_files SET created_at = uploaded_at, updated_at = uploaded_at;
UPDATE exam_files SET updated_at = created_at;
UPDATE exam_offline_results SET created_at = entered_at;
UPDATE exam_package_items t SET created_at = p.created_at, updated_at = p.created_at FROM exam_packages p WHERE p.id = t.package_id;
UPDATE exam_package_reviews SET updated_at = created_at;
UPDATE exam_room_field_notes SET updated_at = created_at;
UPDATE exam_room_report_absences SET created_at = updated_at;
UPDATE exam_room_seats SET updated_at = created_at;
UPDATE exam_room_supervisors SET updated_at = created_at;
UPDATE exam_schedule_participants SET updated_at = created_at;
UPDATE exam_session_audit_logs SET updated_at = created_at;
UPDATE exam_session_events SET updated_at = created_at;
UPDATE question_versions SET updated_at = created_at;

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
