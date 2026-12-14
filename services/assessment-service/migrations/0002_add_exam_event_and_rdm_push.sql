ALTER TABLE assessment_items
    ADD COLUMN exam_event_id UUID NULL;

CREATE INDEX assessment_items_ta_event_idx
    ON assessment_items (teaching_assignment_id, exam_event_id)
    WHERE deleted_at IS NULL AND exam_event_id IS NOT NULL;

UPDATE assessment_items AS item
SET exam_event_id = matched.event_id
FROM (
    SELECT ss.assessment_item_id, MIN(es.event_id::text)::uuid AS event_id
    FROM student_scores AS ss
    JOIN assessment_items AS ai ON ai.id = ss.assessment_item_id
    JOIN exam_scores AS es ON es.enrollment_id = ss.enrollment_id
        AND es.event_id IS NOT NULL
        AND lower(trim(es.event_name)) = lower(trim(ai.name))
        AND es.exam_type = ai.type
    WHERE ai.deleted_at IS NULL AND NOT ai.is_final_override
    GROUP BY ss.assessment_item_id
    HAVING COUNT(DISTINCT es.event_id) = 1
) AS matched
WHERE item.id = matched.assessment_item_id;

CREATE TABLE rdm_accounts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL UNIQUE,
    username VARCHAR(100) NOT NULL,
    password_ciphertext TEXT NOT NULL,
    verified_at TIMESTAMPTZ NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE rdm_pushes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    teaching_assignment_id UUID NOT NULL,
    pushed_by_id UUID NOT NULL,
    batch_id UUID NULL,
    status VARCHAR(10) NOT NULL CHECK (status IN ('SUCCESS', 'FAILED', 'SKIPPED')),
    step VARCHAR(20) NULL CHECK (
        step IS NULL
        OR step IN (
            'login',
            'classes',
            'template',
            'import',
            'rows',
            'send',
            'cancel',
            'weights',
            'snapshot',
            'match',
            'compare'
        )
    ),
    message TEXT NULL,
    written INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX rdm_pushes_ta_created_idx
    ON rdm_pushes (teaching_assignment_id, created_at DESC);

CREATE INDEX rdm_pushes_batch_idx
    ON rdm_pushes (batch_id);
