ALTER TABLE teaching_assignments
    ADD COLUMN removed_empty_at timestamptz,
    ADD CONSTRAINT teaching_assignments_removed_empty_deleted
        CHECK (removed_empty_at IS NULL OR deleted_at IS NOT NULL) NOT VALID;
