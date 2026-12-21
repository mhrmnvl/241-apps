ALTER TABLE cocurricular_activities
    ADD COLUMN submitted_at TIMESTAMPTZ NULL,
    ADD COLUMN submitted_by_id UUID NULL,
    ADD COLUMN scores_updated_at TIMESTAMPTZ NULL,
    ADD COLUMN submitted_scores JSONB NULL;

UPDATE cocurricular_activities ca
SET
    submitted_at = COALESCE(
        (SELECT MAX(cs.updated_at) FROM cocurricular_scores cs WHERE cs.activity_id = ca.id),
        ca.updated_at
    ),
    submitted_by_id = ca.created_by_user_id,
    scores_updated_at = (
        SELECT MAX(cs.updated_at) FROM cocurricular_scores cs WHERE cs.activity_id = ca.id
    ),
    submitted_scores = (
        SELECT COALESCE(
            jsonb_object_agg(cs.enrollment_id::text, cs.level),
            '{}'::jsonb
        )
        FROM cocurricular_scores cs
        WHERE cs.activity_id = ca.id
    )
WHERE ca.deleted_at IS NULL
  AND EXISTS (SELECT 1 FROM cocurricular_scores cs WHERE cs.activity_id = ca.id);
