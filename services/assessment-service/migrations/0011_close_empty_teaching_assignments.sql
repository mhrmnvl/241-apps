CREATE TABLE teaching_assignment_closures (
    teaching_assignment_id uuid PRIMARY KEY,
    classroom_id uuid NOT NULL,
    semester_id uuid NOT NULL,
    subject_id uuid NOT NULL,
    has_other_assignment boolean NOT NULL,
    version text NOT NULL,
    requested_by_id uuid NOT NULL,
    status text NOT NULL CHECK (status IN ('PENDING', 'COMPLETED')),
    pending_details jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CHECK ((status = 'PENDING') = (pending_details IS NOT NULL))
);

CREATE INDEX teaching_assignment_closures_semester_id_idx
    ON teaching_assignment_closures (semester_id, classroom_id, status);

CREATE TRIGGER set_updated_at BEFORE UPDATE ON teaching_assignment_closures
    FOR EACH ROW WHEN (NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at)
    EXECUTE FUNCTION set_updated_at();

CREATE FUNCTION guard_assignment_write() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    assignment_id uuid;
BEGIN
    IF TG_TABLE_NAME = 'student_scores' THEN
        SELECT teaching_assignment_id INTO assignment_id FROM assessment_items WHERE id = NEW.assessment_item_id;
    ELSE
        assignment_id := NEW.teaching_assignment_id;
    END IF;
    PERFORM pg_advisory_xact_lock_shared(hashtextextended('score-assignment:' || assignment_id::text, 0));
    IF EXISTS (SELECT 1 FROM teaching_assignment_closures WHERE teaching_assignment_id = assignment_id) THEN
        RAISE EXCEPTION USING ERRCODE = 'P4090', MESSAGE = 'ASSIGNMENT_CLOSED';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER guard_assignment_write BEFORE INSERT OR UPDATE ON assessment_weights
    FOR EACH ROW EXECUTE FUNCTION guard_assignment_write();
CREATE TRIGGER guard_assignment_write BEFORE INSERT OR UPDATE ON assessment_items
    FOR EACH ROW EXECUTE FUNCTION guard_assignment_write();
CREATE TRIGGER guard_assignment_write BEFORE INSERT OR UPDATE ON student_scores
    FOR EACH ROW EXECUTE FUNCTION guard_assignment_write();
CREATE TRIGGER guard_assignment_write BEFORE INSERT OR UPDATE ON score_submissions
    FOR EACH ROW EXECUTE FUNCTION guard_assignment_write();
CREATE TRIGGER guard_assignment_write BEFORE INSERT OR UPDATE ON rdm_pushes
    FOR EACH ROW EXECUTE FUNCTION guard_assignment_write();

CREATE FUNCTION guard_exam_score_write() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM pg_advisory_xact_lock_shared(hashtextextended('score-class:' || NEW.classroom_id::text || ':' || NEW.semester_id::text, 0));
    IF EXISTS (
        SELECT 1 FROM teaching_assignment_closures
        WHERE classroom_id = NEW.classroom_id AND semester_id = NEW.semester_id AND subject_id = NEW.subject_id
          AND status = 'PENDING' AND NOT has_other_assignment
    ) THEN
        RAISE EXCEPTION USING ERRCODE = 'P4090', MESSAGE = 'ASSIGNMENT_CLOSED';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER guard_exam_score_write BEFORE INSERT OR UPDATE ON exam_scores
    FOR EACH ROW EXECUTE FUNCTION guard_exam_score_write();
