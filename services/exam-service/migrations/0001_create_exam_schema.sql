CREATE TABLE exam_files (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    storage_key TEXT NOT NULL CONSTRAINT exam_files_storage_key_key UNIQUE,
    mime_type VARCHAR(100) NOT NULL,
    size_bytes INTEGER NOT NULL,
    original_name VARCHAR(255) NOT NULL,
    uploaded_by_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE seb_configs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    config_key CHAR(64) NOT NULL CONSTRAINT seb_configs_config_key_key UNIQUE,
    storage_key VARCHAR(255) NOT NULL,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_by_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE exam_packages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title VARCHAR(200) NOT NULL,
    subject_id UUID NOT NULL,
    grade_id UUID NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'DRAFT'
        CHECK (status IN ('DRAFT', 'SUBMITTED', 'RETURNED', 'APPROVED', 'LOCKED')),
    locked_at TIMESTAMPTZ NULL,
    created_by_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX exam_packages_subject_id_grade_id_status_idx
    ON exam_packages (subject_id, grade_id, status);

CREATE INDEX exam_packages_status_idx
    ON exam_packages (status);

CREATE TABLE exam_package_reviews (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    package_id UUID NOT NULL REFERENCES exam_packages(id) ON DELETE RESTRICT,
    action VARCHAR(20) NOT NULL CHECK (action IN ('SUBMIT', 'APPROVE', 'RETURN')),
    by_user_id UUID NOT NULL,
    note TEXT NULL,
    question_notes JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX exam_package_reviews_package_id_created_at_idx
    ON exam_package_reviews (package_id, created_at);

CREATE TABLE questions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    package_id UUID NOT NULL REFERENCES exam_packages(id) ON DELETE RESTRICT,
    subject_id UUID NOT NULL,
    grade_id UUID NOT NULL,
    author_employee_id UUID NOT NULL,
    type VARCHAR(30) NOT NULL
        CHECK (type IN ('MULTIPLE_CHOICE', 'MULTIPLE_RESPONSE', 'TRUE_FALSE', 'SHORT_ANSWER', 'ESSAY')),
    current_version INTEGER NOT NULL DEFAULT 1,
    revision INTEGER NOT NULL DEFAULT 1,
    copied_from_question_id UUID NULL,
    copied_from_version INTEGER NULL,
    created_by_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX questions_subject_id_grade_id_idx
    ON questions (subject_id, grade_id);

CREATE INDEX questions_author_employee_id_idx
    ON questions (author_employee_id);

CREATE INDEX questions_package_id_idx
    ON questions (package_id);

CREATE TABLE question_versions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    question_id UUID NOT NULL REFERENCES questions(id) ON DELETE RESTRICT,
    number INTEGER NOT NULL,
    body_html TEXT NOT NULL,
    content JSONB NOT NULL,
    points DOUBLE PRECISION NOT NULL DEFAULT 1,
    created_by_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT question_versions_question_id_number_key UNIQUE (question_id, number)
);

CREATE TABLE exam_package_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    package_id UUID NOT NULL REFERENCES exam_packages(id) ON DELETE RESTRICT,
    question_id UUID NOT NULL REFERENCES questions(id) ON DELETE RESTRICT,
    question_version INTEGER NOT NULL,
    position INTEGER NOT NULL,
    resolution VARCHAR(20) NOT NULL DEFAULT 'NORMAL'
        CHECK (resolution IN ('NORMAL', 'BONUS_ALL', 'KEY_OVERRIDE')),
    override_content JSONB NULL,
    adjusted_by_id UUID NULL,
    adjusted_reason VARCHAR(300) NULL,
    adjusted_at TIMESTAMPTZ NULL,
    CONSTRAINT exam_package_items_package_id_question_id_key UNIQUE (package_id, question_id),
    CONSTRAINT exam_package_items_package_id_position_key UNIQUE (package_id, position)
);

CREATE INDEX exam_package_items_question_id_idx
    ON exam_package_items (question_id);

CREATE TABLE exam_policy_presets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(80) NOT NULL
        CONSTRAINT exam_policy_presets_name_key UNIQUE
        CHECK (name IN ('DAILY', 'ASSIGNMENT', 'MIDTERM', 'FINAL')),
    policy JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO exam_policy_presets (name, policy)
VALUES
    (
        'DAILY',
        '{"violationLimit":3,"focusThresholdMs":10000,"heartbeatIntervalMs":15000,"gapRecordedMs":60000,"gapTokenMs":300000,"gapViolationFrom":2,"tokenSlotSeconds":600,"lateToleranceMinutes":15,"minSubmitMinutes":0,"autoOpenLeadMinutes":5,"autoCloseGraceMinutes":15,"shuffleQuestions":true,"shuffleChoices":true,"allowWeb":true}'::jsonb
    ),
    (
        'ASSIGNMENT',
        '{"violationLimit":3,"focusThresholdMs":10000,"heartbeatIntervalMs":15000,"gapRecordedMs":300000,"gapTokenMs":1800000,"gapViolationFrom":3,"tokenSlotSeconds":600,"lateToleranceMinutes":15,"minSubmitMinutes":0,"autoOpenLeadMinutes":5,"autoCloseGraceMinutes":15,"shuffleQuestions":true,"shuffleChoices":true,"allowWeb":true}'::jsonb
    ),
    (
        'MIDTERM',
        '{"violationLimit":3,"focusThresholdMs":10000,"heartbeatIntervalMs":15000,"gapRecordedMs":60000,"gapTokenMs":300000,"gapViolationFrom":2,"tokenSlotSeconds":600,"lateToleranceMinutes":15,"minSubmitMinutes":0,"autoOpenLeadMinutes":5,"autoCloseGraceMinutes":15,"shuffleQuestions":true,"shuffleChoices":true,"allowWeb":true}'::jsonb
    ),
    (
        'FINAL',
        '{"violationLimit":3,"focusThresholdMs":10000,"heartbeatIntervalMs":15000,"gapRecordedMs":60000,"gapTokenMs":300000,"gapViolationFrom":2,"tokenSlotSeconds":600,"lateToleranceMinutes":15,"minSubmitMinutes":0,"autoOpenLeadMinutes":5,"autoCloseGraceMinutes":15,"shuffleQuestions":true,"shuffleChoices":true,"allowWeb":true}'::jsonb
    )
ON CONFLICT (name) DO NOTHING;

CREATE TABLE exam_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    semester_id UUID NOT NULL,
    name VARCHAR(150) NOT NULL,
    type VARCHAR(20) NOT NULL CHECK (type IN ('DAILY', 'ASSIGNMENT', 'MIDTERM', 'FINAL')),
    starts_at TIMESTAMPTZ NOT NULL,
    ends_at TIMESTAMPTZ NOT NULL,
    late_tolerance_minutes INTEGER NOT NULL DEFAULT 30,
    min_submit_minutes INTEGER NOT NULL DEFAULT 20,
    status VARCHAR(20) NOT NULL DEFAULT 'DRAFT'
        CHECK (status IN ('DRAFT', 'ACTIVE', 'COMPLETED')),
    created_by_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX exam_events_semester_id_status_idx
    ON exam_events (semester_id, status);

CREATE TABLE exam_activities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    semester_id UUID NOT NULL,
    event_id UUID NULL,
    grade_id UUID NOT NULL,
    subject_id UUID NOT NULL,
    package_id UUID NULL,
    type VARCHAR(20) NOT NULL CHECK (type IN ('DAILY', 'ASSIGNMENT', 'MIDTERM', 'FINAL')),
    token_mode VARCHAR(20) NOT NULL DEFAULT 'ROTATING'
        CHECK (token_mode IN ('ROTATING', 'STATIC')),
    token_rotation INTEGER NOT NULL DEFAULT 0,
    preset_id UUID NULL REFERENCES exam_policy_presets(id) ON DELETE SET NULL,
    policy JSONB NOT NULL,
    starts_at TIMESTAMPTZ NOT NULL,
    ends_at TIMESTAMPTZ NOT NULL,
    duration_minutes INTEGER NOT NULL,
    delivery_mode VARCHAR(20) NOT NULL DEFAULT 'ONLINE'
        CHECK (delivery_mode IN ('ONLINE', 'OFFLINE')),
    offline_kind VARCHAR(20) NULL
        CONSTRAINT exam_activities_offline_kind_enum_check
        CHECK (offline_kind IS NULL OR offline_kind IN ('WRITTEN', 'PRACTICAL')),
    max_score DOUBLE PRECISION NOT NULL DEFAULT 100,
    auto_status BOOLEAN NOT NULL DEFAULT TRUE,
    status VARCHAR(20) NOT NULL DEFAULT 'DRAFT'
        CHECK (status IN ('DRAFT', 'SCHEDULED', 'ACTIVE', 'CLOSED')),
    created_by_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT exam_activities_offline_kind_check
        CHECK ((delivery_mode = 'OFFLINE') = (offline_kind IS NOT NULL)),
    CONSTRAINT exam_activities_offline_without_package_check
        CHECK (delivery_mode <> 'OFFLINE' OR package_id IS NULL)
);

CREATE INDEX exam_activities_semester_id_status_idx
    ON exam_activities (semester_id, status);

CREATE INDEX exam_activities_grade_id_starts_at_idx
    ON exam_activities (grade_id, starts_at);

CREATE TABLE exam_activity_audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    activity_id UUID NOT NULL REFERENCES exam_activities(id) ON DELETE CASCADE,
    actor_id UUID NOT NULL,
    action VARCHAR(40) NOT NULL,
    before JSONB NULL,
    after JSONB NULL,
    at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX exam_activity_audit_logs_activity_id_at_idx
    ON exam_activity_audit_logs (activity_id, at);

CREATE TABLE exam_schedules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    package_id UUID NULL REFERENCES exam_packages(id) ON DELETE RESTRICT,
    delivery_mode VARCHAR(20) NOT NULL DEFAULT 'ONLINE'
        CHECK (delivery_mode IN ('ONLINE', 'OFFLINE')),
    classroom_id UUID NOT NULL,
    semester_id UUID NOT NULL,
    event_id UUID NULL REFERENCES exam_events(id) ON DELETE SET NULL,
    starts_at TIMESTAMPTZ NOT NULL,
    ends_at TIMESTAMPTZ NOT NULL,
    duration_minutes INTEGER NOT NULL,
    type VARCHAR(20) NOT NULL DEFAULT 'DAILY'
        CHECK (type IN ('DAILY', 'ASSIGNMENT', 'MIDTERM', 'FINAL')),
    kind VARCHAR(20) NOT NULL DEFAULT 'REGULAR'
        CHECK (kind IN ('REGULAR', 'MAKEUP')),
    makeup_of_id UUID NULL REFERENCES exam_schedules(id) ON DELETE RESTRICT,
    token_rotation INTEGER NOT NULL DEFAULT 0,
    activity_id UUID NULL REFERENCES exam_activities(id) ON DELETE SET NULL,
    min_submit_minutes INTEGER NOT NULL DEFAULT 0,
    status VARCHAR(20) NOT NULL DEFAULT 'SCHEDULED'
        CHECK (status IN ('SCHEDULED', 'CANCELLED')),
    created_by_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT exam_schedules_makeup_pairing_check
        CHECK ((kind = 'MAKEUP') = (makeup_of_id IS NOT NULL)),
    CONSTRAINT exam_schedules_offline_without_package_check
        CHECK (delivery_mode <> 'OFFLINE' OR package_id IS NULL)
);

CREATE INDEX exam_schedules_classroom_id_starts_at_idx
    ON exam_schedules (classroom_id, starts_at);

CREATE INDEX exam_schedules_package_id_idx
    ON exam_schedules (package_id);

CREATE INDEX exam_schedules_makeup_of_id_idx
    ON exam_schedules (makeup_of_id);

CREATE INDEX exam_schedules_event_id_idx
    ON exam_schedules (event_id);

CREATE INDEX exam_schedules_activity_id_idx
    ON exam_schedules (activity_id);

CREATE TABLE exam_schedule_participants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    schedule_id UUID NOT NULL REFERENCES exam_schedules(id) ON DELETE RESTRICT,
    student_id UUID NOT NULL,
    reason VARCHAR(20) NOT NULL CHECK (reason IN ('SICK', 'PERMITTED', 'ABSENT', 'OTHER')),
    note VARCHAR(200) NULL,
    added_by_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT exam_schedule_participants_schedule_id_student_id_key UNIQUE (schedule_id, student_id)
);

CREATE INDEX exam_schedule_participants_student_id_idx
    ON exam_schedule_participants (student_id);

CREATE TABLE exam_rooms (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    event_id UUID NOT NULL REFERENCES exam_events(id) ON DELETE RESTRICT,
    code VARCHAR(30) NOT NULL,
    name VARCHAR(100) NOT NULL,
    building VARCHAR(100) NULL,
    capacity INTEGER NOT NULL,
    technician_user_id UUID NULL,
    token_rotation INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT exam_rooms_event_id_code_key UNIQUE (event_id, code)
);

CREATE INDEX exam_rooms_technician_user_id_idx
    ON exam_rooms (technician_user_id);

CREATE TABLE exam_room_seats (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    room_id UUID NOT NULL REFERENCES exam_rooms(id) ON DELETE CASCADE,
    event_id UUID NOT NULL,
    student_id UUID NOT NULL,
    classroom_id UUID NOT NULL,
    seat_number INTEGER NOT NULL,
    allow_late_entry BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT exam_room_seats_event_id_student_id_key UNIQUE (event_id, student_id),
    CONSTRAINT exam_room_seats_room_id_seat_number_key UNIQUE (room_id, seat_number)
);

CREATE INDEX exam_room_seats_student_id_idx
    ON exam_room_seats (student_id);

CREATE TABLE exam_room_supervisors (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    room_id UUID NOT NULL REFERENCES exam_rooms(id) ON DELETE CASCADE,
    starts_at TIMESTAMPTZ NOT NULL,
    ends_at TIMESTAMPTZ NOT NULL,
    scheduled_user_id UUID NULL,
    actual_user_id UUID NULL,
    substituted_by_admin_id UUID NULL,
    substitute_reason VARCHAR(200) NULL,
    substituted_at TIMESTAMPTZ NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX exam_room_supervisors_room_id_starts_at_ends_at_idx
    ON exam_room_supervisors (room_id, starts_at, ends_at);

CREATE INDEX exam_room_supervisors_actual_user_id_starts_at_ends_at_idx
    ON exam_room_supervisors (actual_user_id, starts_at, ends_at);

CREATE TABLE exam_room_reports (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    room_id UUID NOT NULL REFERENCES exam_rooms(id) ON DELETE CASCADE,
    supervisor_slot_id UUID NOT NULL
        CONSTRAINT exam_room_reports_supervisor_slot_id_key UNIQUE,
    condition VARCHAR(30) NOT NULL DEFAULT 'SMOOTH'
        CHECK (condition IN ('SMOOTH', 'TECHNICAL_ISSUE', 'DISCIPLINARY_NOTE')),
    incident_notes TEXT NULL,
    submitted_by_user_id UUID NULL,
    submitted_at TIMESTAMPTZ NULL,
    verified_by_user_id UUID NULL,
    verified_at TIMESTAMPTZ NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'DRAFT'
        CHECK (status IN ('DRAFT', 'SUBMITTED', 'VERIFIED')),
    attachment_storage_key VARCHAR(255) NULL,
    attachment_mime_type VARCHAR(100) NULL,
    attachment_size_bytes INTEGER NULL,
    attachment_original_name VARCHAR(255) NULL,
    attachment_uploaded_by_id UUID NULL,
    attachment_uploaded_at TIMESTAMPTZ NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX exam_room_reports_room_id_status_idx
    ON exam_room_reports (room_id, status);

CREATE TABLE exam_room_report_absences (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    report_id UUID NOT NULL REFERENCES exam_room_reports(id) ON DELETE CASCADE,
    student_id UUID NOT NULL,
    schedule_id UUID NOT NULL,
    reason VARCHAR(20) NOT NULL CHECK (reason IN ('SICK', 'PERMITTED', 'ABSENT', 'OTHER')),
    note VARCHAR(200) NULL,
    recorded_by UUID NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT exam_room_report_absences_report_id_student_id_schedule_id_key
        UNIQUE (report_id, student_id, schedule_id)
);

CREATE INDEX exam_room_report_absences_schedule_id_student_id_idx
    ON exam_room_report_absences (schedule_id, student_id);

CREATE TABLE exam_room_field_notes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    report_id UUID NOT NULL REFERENCES exam_room_reports(id) ON DELETE CASCADE,
    student_id UUID NOT NULL,
    session_id UUID NULL,
    category VARCHAR(50) NOT NULL,
    note VARCHAR(300) NOT NULL,
    recorded_by UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX exam_room_field_notes_report_id_student_id_idx
    ON exam_room_field_notes (report_id, student_id);

CREATE TABLE exam_attendance_files (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    event_id UUID NOT NULL REFERENCES exam_events(id) ON DELETE CASCADE,
    kind VARCHAR(20) NOT NULL CHECK (kind IN ('STUDENT', 'SUPERVISOR', 'TECHNICIAN')),
    room_id UUID NULL,
    slot_id UUID NULL,
    day VARCHAR(10) NOT NULL,
    scope_key VARCHAR(120) NOT NULL CONSTRAINT exam_attendance_files_scope_key_key UNIQUE,
    storage_key VARCHAR(255) NOT NULL,
    mime_type VARCHAR(100) NOT NULL,
    size_bytes INTEGER NOT NULL,
    original_name VARCHAR(255) NOT NULL,
    uploaded_by_id UUID NOT NULL,
    uploaded_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX exam_attendance_files_event_id_kind_day_idx
    ON exam_attendance_files (event_id, kind, day);

CREATE TABLE exam_sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    schedule_id UUID NOT NULL REFERENCES exam_schedules(id) ON DELETE RESTRICT,
    student_id UUID NOT NULL,
    user_id UUID NOT NULL,
    device_id VARCHAR(100) NULL,
    enrollment_id UUID NULL,
    shuffle_seed VARCHAR(32) NOT NULL,
    started_at TIMESTAMPTZ NOT NULL,
    deadline TIMESTAMPTZ NOT NULL,
    finalize_at TIMESTAMPTZ NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'IN_PROGRESS'
        CHECK (status IN ('IN_PROGRESS', 'SUBMITTED', 'EXPIRED', 'GRADED')),
    submitted_at TIMESTAMPTZ NULL,
    raw_score DOUBLE PRECISION NULL,
    max_score DOUBLE PRECISION NULL,
    released_at TIMESTAMPTZ NULL,
    released_by_id UUID NULL,
    graded_at TIMESTAMPTZ NULL,
    violation_count INTEGER NOT NULL DEFAULT 0,
    last_seen_at TIMESTAMPTZ NULL,
    absent_since TIMESTAMPTZ NULL,
    room_id UUID NULL REFERENCES exam_rooms(id) ON DELETE SET NULL,
    seat_number INTEGER NULL,
    requires_token_reentry BOOLEAN NOT NULL DEFAULT FALSE,
    locked_by_violation BOOLEAN NOT NULL DEFAULT FALSE,
    client VARCHAR(20) NOT NULL DEFAULT 'ISTIQRA'
        CHECK (client IN ('ISTIQRA', 'SEB')),
    allow_late_entry BOOLEAN NOT NULL DEFAULT FALSE,
    extra_minutes INTEGER NOT NULL DEFAULT 0,
    kiosk_mode VARCHAR(32) NOT NULL DEFAULT 'PINNED',
    synced_answer_count INTEGER NOT NULL DEFAULT 0,
    unsynced_count INTEGER NOT NULL DEFAULT 0,
    last_battery_level INTEGER NULL,
    is_charging BOOLEAN NULL,
    policy JSONB NULL,
    dnd_granted BOOLEAN NULL,
    lock_task_active BOOLEAN NULL,
    battery_unrestricted BOOLEAN NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT exam_sessions_schedule_id_student_id_key UNIQUE (schedule_id, student_id)
);

CREATE INDEX exam_sessions_status_finalize_at_idx
    ON exam_sessions (status, finalize_at);

CREATE INDEX exam_sessions_room_id_idx
    ON exam_sessions (room_id);

CREATE TABLE exam_answers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id UUID NOT NULL REFERENCES exam_sessions(id) ON DELETE RESTRICT,
    question_id UUID NOT NULL REFERENCES questions(id) ON DELETE RESTRICT,
    answer JSONB NOT NULL,
    client_id VARCHAR(64) NOT NULL,
    received_after_deadline BOOLEAN NOT NULL DEFAULT FALSE,
    score DOUBLE PRECISION NULL,
    graded_by_id UUID NULL,
    graded_at TIMESTAMPTZ NULL,
    grade_note VARCHAR(500) NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT exam_answers_session_id_question_id_key UNIQUE (session_id, question_id),
    CONSTRAINT exam_answers_session_id_client_id_key UNIQUE (session_id, client_id)
);

CREATE INDEX exam_answers_question_id_idx
    ON exam_answers (question_id);

CREATE TABLE exam_access_attempts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    schedule_id UUID NOT NULL,
    student_id UUID NOT NULL,
    failures INTEGER NOT NULL DEFAULT 0,
    locked_until TIMESTAMPTZ NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT exam_access_attempts_schedule_id_student_id_key UNIQUE (schedule_id, student_id)
);

CREATE TABLE score_publications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id UUID NOT NULL
        CONSTRAINT score_publications_session_id_key UNIQUE
        REFERENCES exam_sessions(id) ON DELETE RESTRICT,
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING'
        CHECK (status IN ('PENDING', 'SENT')),
    attempts INTEGER NOT NULL DEFAULT 0,
    permanent_failures INTEGER NOT NULL DEFAULT 0,
    last_error VARCHAR(300) NULL,
    last_attempt_at TIMESTAMPTZ NULL,
    sent_at TIMESTAMPTZ NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX score_publications_status_last_attempt_at_idx
    ON score_publications (status, last_attempt_at);

CREATE TABLE exam_session_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id UUID NOT NULL REFERENCES exam_sessions(id) ON DELETE CASCADE,
    client_id VARCHAR(64) NOT NULL,
    type VARCHAR(30) NOT NULL CHECK (
        type IN (
            'PERMISSION_DIALOG',
            'SCREEN_OFF',
            'FOCUS_LOST_BRIEF',
            'OVERLAY_OR_SHADE',
            'CALL_OR_MIC_ACTIVE',
            'ABSENCE_GAP',
            'SCREEN_SHARE_DETECTED',
            'LEFT_APP',
            'VIOLATION_LOCKED',
            'CALL_SUSPENDED'
        )
    ),
    is_violation BOOLEAN NOT NULL DEFAULT FALSE,
    detail VARCHAR(200) NULL,
    occurred_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT exam_session_events_session_id_client_id_key UNIQUE (session_id, client_id)
);

CREATE INDEX exam_session_events_session_id_occurred_at_idx
    ON exam_session_events (session_id, occurred_at);

CREATE TABLE exam_session_audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id UUID NULL,
    room_id UUID NULL,
    schedule_id UUID NULL,
    action VARCHAR(40) NOT NULL CHECK (
        action IN (
            'RELEASE_DEVICE',
            'REOPEN_SESSION',
            'RESET_SESSION',
            'EXTEND_TIME',
            'ALLOW_WEB_CLIENT',
            'ALLOW_LATE_ENTRY',
            'ROTATE_ROOM_TOKEN',
            'SUBSTITUTE_SUPERVISOR',
            'ASSIGN_SUPERVISOR',
            'SUBMIT_ROOM_REPORT',
            'VERIFY_ROOM_REPORT',
            'REOPEN_ROOM_REPORT',
            'CLOSED_BY_ADMIN',
            'RESET_CREDENTIALS',
            'REPLACE_ROOM_REPORT_FILE',
            'UPLOAD_ATTENDANCE_FILE'
        )
    ),
    actor_id UUID NOT NULL,
    reason VARCHAR(300) NOT NULL,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX exam_session_audit_logs_session_id_created_at_idx
    ON exam_session_audit_logs (session_id, created_at);

CREATE INDEX exam_session_audit_logs_room_id_created_at_idx
    ON exam_session_audit_logs (room_id, created_at);

CREATE TABLE exam_offline_results (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    schedule_id UUID NOT NULL REFERENCES exam_schedules(id) ON DELETE RESTRICT,
    student_id UUID NOT NULL,
    raw_score DOUBLE PRECISION NULL,
    note VARCHAR(300) NOT NULL DEFAULT '',
    entered_by_id UUID NOT NULL,
    entered_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    publication_status VARCHAR(20) NULL
        CHECK (publication_status IS NULL OR publication_status IN ('PENDING', 'SENT', 'FAILED')),
    publication_attempts INTEGER NOT NULL DEFAULT 0,
    publication_error VARCHAR(300) NULL,
    last_attempt_at TIMESTAMPTZ NULL,
    sent_at TIMESTAMPTZ NULL,
    CONSTRAINT exam_offline_results_schedule_id_student_id_key UNIQUE (schedule_id, student_id)
);

CREATE INDEX exam_offline_results_schedule_id_idx
    ON exam_offline_results (schedule_id);

CREATE INDEX exam_offline_results_publication_status_last_attempt_at_idx
    ON exam_offline_results (publication_status, last_attempt_at);
