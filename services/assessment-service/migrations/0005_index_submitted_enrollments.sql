ALTER TABLE score_submissions
    ADD COLUMN enrollment_ids JSONB
    GENERATED ALWAYS AS (jsonb_path_query_array(rows, '$[*].enrollmentId')) STORED;

CREATE INDEX score_submissions_enrollment_ids_idx
    ON score_submissions USING GIN (enrollment_ids);

DROP INDEX score_submissions_rows_idx;
