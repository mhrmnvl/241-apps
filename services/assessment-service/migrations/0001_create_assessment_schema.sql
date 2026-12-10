CREATE TABLE assessment_weights (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    teaching_assignment_id UUID NOT NULL,
    type VARCHAR(20) NOT NULL CHECK (type IN ('DAILY', 'MIDTERM', 'FINAL', 'ASSIGNMENT', 'PRACTICAL')),
    weight DOUBLE PRECISION NOT NULL CHECK (weight >= 0 AND weight <= 100),
    CONSTRAINT assessment_weights_assignment_type_key UNIQUE (teaching_assignment_id, type)
);

CREATE INDEX assessment_weights_teaching_assignment_id_idx
    ON assessment_weights (teaching_assignment_id);

CREATE TABLE assessment_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    teaching_assignment_id UUID NOT NULL,
    name VARCHAR(100) NOT NULL,
    type VARCHAR(20) NOT NULL CHECK (type IN ('DAILY', 'MIDTERM', 'FINAL', 'ASSIGNMENT', 'PRACTICAL')),
    weight DOUBLE PRECISION NOT NULL DEFAULT 1 CHECK (weight > 0),
    max_score DOUBLE PRECISION NOT NULL DEFAULT 100 CHECK (max_score > 0),
    material VARCHAR(500) NULL,
    kktp INTEGER NULL CHECK (kktp IS NULL OR (kktp >= 0 AND kktp <= 100)),
    assessment_date DATE NULL,
    is_final_override BOOLEAN NOT NULL DEFAULT FALSE,
    deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX assessment_items_teaching_assignment_id_idx
    ON assessment_items (teaching_assignment_id);

CREATE INDEX assessment_items_teaching_assignment_active_idx
    ON assessment_items (teaching_assignment_id)
    WHERE deleted_at IS NULL;

CREATE TABLE student_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    enrollment_id UUID NOT NULL,
    assessment_item_id UUID NOT NULL REFERENCES assessment_items(id) ON DELETE RESTRICT,
    score DOUBLE PRECISION NULL,
    adjusted_score DOUBLE PRECISION NULL,
    adjusted_by_id UUID NULL,
    adjusted_at TIMESTAMPTZ NULL,
    note TEXT NULL,
    corrected_by_id UUID NULL,
    corrected_at TIMESTAMPTZ NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ NULL,
    CONSTRAINT student_scores_enrollment_item_key UNIQUE (enrollment_id, assessment_item_id)
);

CREATE INDEX student_scores_enrollment_id_idx
    ON student_scores (enrollment_id);

CREATE INDEX student_scores_assessment_item_id_idx
    ON student_scores (assessment_item_id);

CREATE TABLE score_submissions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    teaching_assignment_id UUID NOT NULL,
    submitted_by_id UUID NULL,
    submitted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    weights JSONB NOT NULL DEFAULT '[]'::jsonb,
    rows JSONB NOT NULL DEFAULT '[]'::jsonb
);

CREATE INDEX score_submissions_assignment_submitted_at_idx
    ON score_submissions (teaching_assignment_id, submitted_at DESC);

CREATE INDEX score_submissions_rows_idx
    ON score_submissions USING GIN (rows jsonb_path_ops);

CREATE TABLE attendances (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    enrollment_id UUID NOT NULL,
    schedule_id UUID NULL,
    date DATE NOT NULL,
    status VARCHAR(20) NOT NULL CHECK (status IN ('PRESENT', 'ABSENT', 'LATE', 'EXCUSED', 'SICK')),
    note TEXT NULL,
    deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX attendances_enrollment_date_schedule_key
    ON attendances (enrollment_id, date, schedule_id) NULLS NOT DISTINCT;

CREATE INDEX attendances_enrollment_id_idx
    ON attendances (enrollment_id);

CREATE INDEX attendances_schedule_id_idx
    ON attendances (schedule_id);

CREATE INDEX attendances_date_active_idx
    ON attendances (date)
    WHERE deleted_at IS NULL;

CREATE TABLE report_cards (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    enrollment_id UUID NOT NULL CONSTRAINT report_cards_enrollment_id_key UNIQUE,
    total_average DOUBLE PRECISION NULL,
    rank INTEGER NULL,
    employee_note TEXT NULL,
    is_published BOOLEAN NOT NULL DEFAULT FALSE,
    rapor_snapshot JSONB NULL,
    deleted_at TIMESTAMPTZ NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE report_card_subjects (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    report_card_id UUID NOT NULL REFERENCES report_cards(id) ON DELETE CASCADE,
    subject_id UUID NOT NULL,
    subject_code VARCHAR(20) NULL,
    subject_name VARCHAR(100) NOT NULL,
    score DOUBLE PRECISION NOT NULL,
    passing_score INTEGER NOT NULL,
    predicate VARCHAR(2) NOT NULL,
    description VARCHAR(50) NOT NULL,
    is_complete BOOLEAN NOT NULL,
    CONSTRAINT report_card_subjects_card_subject_key UNIQUE (report_card_id, subject_id)
);

CREATE INDEX report_card_subjects_report_card_id_idx
    ON report_card_subjects (report_card_id);

CREATE INDEX report_card_subjects_subject_id_idx
    ON report_card_subjects (subject_id);

CREATE TABLE exam_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    exam_session_id UUID NOT NULL CONSTRAINT exam_scores_exam_session_id_key UNIQUE,
    enrollment_id UUID NOT NULL,
    student_id UUID NOT NULL,
    student_name VARCHAR(200) NULL,
    student_nis VARCHAR(50) NULL,
    subject_id UUID NOT NULL,
    grade_id UUID NOT NULL,
    classroom_id UUID NOT NULL,
    semester_id UUID NOT NULL,
    exam_title VARCHAR(200) NOT NULL,
    event_id UUID NULL,
    event_name VARCHAR(150) NULL,
    exam_type VARCHAR(20) NULL,
    raw_score DOUBLE PRECISION NOT NULL,
    max_score DOUBLE PRECISION NOT NULL,
    score DOUBLE PRECISION NOT NULL,
    graded_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX exam_scores_classroom_subject_semester_idx
    ON exam_scores (classroom_id, subject_id, semester_id);

CREATE INDEX exam_scores_student_id_idx
    ON exam_scores (student_id);

CREATE INDEX exam_scores_semester_event_idx
    ON exam_scores (semester_id, event_id);

CREATE TABLE rdm_settings (
    id INTEGER PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    sumatif_types VARCHAR(20)[] NOT NULL CHECK (
        sumatif_types <@ ARRAY['DAILY', 'MIDTERM', 'FINAL', 'ASSIGNMENT', 'PRACTICAL']::VARCHAR(20)[]
    ),
    sas_type VARCHAR(20) NOT NULL CHECK (
        sas_type IN ('DAILY', 'MIDTERM', 'FINAL', 'ASSIGNMENT', 'PRACTICAL')
    ),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO rdm_settings (id, sumatif_types, sas_type, updated_at)
VALUES (1, ARRAY['DAILY', 'ASSIGNMENT', 'PRACTICAL', 'MIDTERM']::VARCHAR(20)[], 'FINAL', NOW())
ON CONFLICT (id) DO NOTHING;

CREATE TABLE homeroom_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    enrollment_id UUID NOT NULL CONSTRAINT homeroom_records_enrollment_id_key UNIQUE,
    extracurriculars JSONB NOT NULL DEFAULT '[]'::jsonb,
    worship_conduct VARCHAR(1) NULL CHECK (worship_conduct IS NULL OR worship_conduct IN ('A', 'B', 'C', 'D')),
    moral_conduct VARCHAR(1) NULL CHECK (moral_conduct IS NULL OR moral_conduct IN ('A', 'B', 'C', 'D')),
    diligence VARCHAR(1) NULL CHECK (diligence IS NULL OR diligence IN ('A', 'B', 'C', 'D')),
    discipline VARCHAR(1) NULL CHECK (discipline IS NULL OR discipline IN ('A', 'B', 'C', 'D')),
    neatness VARCHAR(1) NULL CHECK (neatness IS NULL OR neatness IN ('A', 'B', 'C', 'D')),
    cleanliness VARCHAR(1) NULL CHECK (cleanliness IS NULL OR cleanliness IN ('A', 'B', 'C', 'D')),
    sick_days INTEGER NULL CHECK (sick_days IS NULL OR sick_days >= 0),
    excused_days INTEGER NULL CHECK (excused_days IS NULL OR excused_days >= 0),
    absent_days INTEGER NULL CHECK (absent_days IS NULL OR absent_days >= 0),
    homeroom_note VARCHAR(500) NULL,
    cocurricular_note VARCHAR(1000) NULL,
    promotion_status VARCHAR(10) NULL CHECK (promotion_status IS NULL OR promotion_status IN ('PROMOTED', 'RETAINED')),
    promotion_target VARCHAR(50) NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE rapor_format_settings (
    key VARCHAR(20) PRIMARY KEY,
    print_place VARCHAR(100) NULL,
    print_date VARCHAR(10) NULL,
    conduct_scale JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE extracurricular_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    extracurricular_id UUID NOT NULL,
    enrollment_id UUID NOT NULL,
    semester_id UUID NOT NULL,
    grade VARCHAR(1) NULL CHECK (grade IS NULL OR grade IN ('A', 'B', 'C', 'D')),
    description VARCHAR(500) NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT extracurricular_scores_extra_enrollment_key UNIQUE (extracurricular_id, enrollment_id)
);

CREATE INDEX extracurricular_scores_semester_extra_idx
    ON extracurricular_scores (semester_id, extracurricular_id);

CREATE TABLE cocurricular_teachers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    classroom_id UUID NOT NULL,
    semester_id UUID NOT NULL,
    employee_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT cocurricular_teachers_classroom_semester_employee_key UNIQUE (classroom_id, semester_id, employee_id)
);

CREATE INDEX cocurricular_teachers_employee_semester_idx
    ON cocurricular_teachers (employee_id, semester_id);

CREATE TABLE cocurricular_activities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    classroom_id UUID NOT NULL,
    semester_id UUID NOT NULL,
    dimension VARCHAR(60) NOT NULL,
    description VARCHAR(255) NOT NULL,
    created_by_user_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX cocurricular_activities_classroom_semester_idx
    ON cocurricular_activities (classroom_id, semester_id);

CREATE TABLE cocurricular_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    activity_id UUID NOT NULL REFERENCES cocurricular_activities(id) ON DELETE CASCADE,
    enrollment_id UUID NOT NULL,
    level VARCHAR(2) NOT NULL CHECK (level IN ('SB', 'B', 'C', 'K')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT cocurricular_scores_activity_enrollment_key UNIQUE (activity_id, enrollment_id)
);

CREATE INDEX cocurricular_scores_enrollment_id_idx
    ON cocurricular_scores (enrollment_id);
