ALTER TABLE files RENAME COLUMN uploaded_by TO uploaded_by_id;

DROP INDEX admission_waves_code_key;
CREATE UNIQUE INDEX admission_waves_code_active_key ON admission_waves (code) WHERE deleted_at IS NULL;
