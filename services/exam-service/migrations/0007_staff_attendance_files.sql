ALTER TABLE exam_attendance_files
    DROP CONSTRAINT exam_attendance_files_kind_check,
    ADD CONSTRAINT exam_attendance_files_kind_check CHECK (kind IN ('STUDENT', 'STAFF'));
