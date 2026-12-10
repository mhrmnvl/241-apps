CREATE TABLE presence_credentials (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL,
  subject_type VARCHAR(16) NOT NULL CHECK (subject_type IN ('STUDENT', 'EMPLOYEE')),
  code VARCHAR(64) NOT NULL,
  status VARCHAR(16) NOT NULL DEFAULT 'ACTIVE' CHECK (status IN ('ACTIVE', 'REVOKED', 'REPLACED')),
  issued_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  issued_by UUID,
  revoked_at TIMESTAMPTZ,
  revoked_reason VARCHAR(255),
  replaced_by_id UUID REFERENCES presence_credentials(id) ON DELETE SET NULL ON UPDATE CASCADE,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX presence_credentials_code_key
  ON presence_credentials (code);

CREATE UNIQUE INDEX presence_credentials_active_user_key
  ON presence_credentials (user_id)
  WHERE status = 'ACTIVE' AND deleted_at IS NULL;

CREATE INDEX presence_credentials_user_id_idx
  ON presence_credentials (user_id);

CREATE INDEX presence_credentials_status_idx
  ON presence_credentials (status);

CREATE TABLE presence_devices (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(100) NOT NULL,
  location VARCHAR(150),
  token_hash VARCHAR(255) NOT NULL,
  token_issued_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  is_active BOOLEAN NOT NULL DEFAULT true,
  last_seen_at TIMESTAMPTZ,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX presence_devices_token_hash_active_key
  ON presence_devices (token_hash)
  WHERE deleted_at IS NULL;

CREATE TABLE presence_scans (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  device_id UUID NOT NULL REFERENCES presence_devices(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  credential_id UUID REFERENCES presence_credentials(id) ON DELETE SET NULL ON UPDATE CASCADE,
  presented_code VARCHAR(64) NOT NULL,
  client_event_id UUID NOT NULL,
  occurred_at TIMESTAMPTZ NOT NULL,
  received_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  outcome VARCHAR(24) NOT NULL CHECK (outcome IN ('ACCEPTED', 'DUPLICATE', 'REJECTED_UNKNOWN', 'REJECTED_REVOKED', 'REJECTED_INACTIVE', 'REJECTED_STALE')),
  rejection_reason VARCHAR(255)
);

CREATE UNIQUE INDEX presence_scans_device_id_client_event_id_key
  ON presence_scans (device_id, client_event_id);

CREATE INDEX presence_scans_credential_id_occurred_at_idx
  ON presence_scans (credential_id, occurred_at DESC);

CREATE INDEX presence_scans_occurred_at_idx
  ON presence_scans (occurred_at DESC);

CREATE INDEX presence_scans_outcome_idx
  ON presence_scans (outcome);

CREATE TABLE work_patterns (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(100) NOT NULL,
  is_default BOOLEAN NOT NULL DEFAULT false,
  grace_minutes INTEGER NOT NULL DEFAULT 0 CHECK (grace_minutes BETWEEN 0 AND 120),
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX work_patterns_single_default_key
  ON work_patterns (is_default)
  WHERE is_default = true AND deleted_at IS NULL;

CREATE TABLE work_pattern_days (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  work_pattern_id UUID NOT NULL REFERENCES work_patterns(id) ON DELETE CASCADE ON UPDATE CASCADE,
  weekday INTEGER NOT NULL CHECK (weekday BETWEEN 0 AND 6),
  is_working_day BOOLEAN NOT NULL DEFAULT true,
  start_time VARCHAR(5) NOT NULL,
  end_time VARCHAR(5) NOT NULL
);

CREATE UNIQUE INDEX work_pattern_days_work_pattern_id_weekday_key
  ON work_pattern_days (work_pattern_id, weekday);

CREATE TABLE work_pattern_assignments (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL,
  work_pattern_id UUID NOT NULL REFERENCES work_patterns(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  effective_from DATE NOT NULL,
  effective_to DATE CHECK (effective_to IS NULL OR effective_to >= effective_from),
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX work_pattern_assignments_user_effective_idx
  ON work_pattern_assignments (user_id, effective_from DESC);

CREATE INDEX work_pattern_assignments_work_pattern_id_idx
  ON work_pattern_assignments (work_pattern_id);

CREATE TABLE non_working_days (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  date DATE NOT NULL,
  name VARCHAR(150) NOT NULL,
  source_calendar_id UUID,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX non_working_days_date_key
  ON non_working_days (date)
  WHERE deleted_at IS NULL;

CREATE TABLE leave_types (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(30) NOT NULL,
  name VARCHAR(100) NOT NULL,
  treatment VARCHAR(16) NOT NULL CHECK (treatment IN ('ON_LEAVE', 'OFFICIAL_DUTY')),
  consumes_quota BOOLEAN NOT NULL DEFAULT false,
  annual_quota INTEGER CHECK (annual_quota IS NULL OR annual_quota BETWEEN 1 AND 365),
  requires_document BOOLEAN NOT NULL DEFAULT false,
  applies_to VARCHAR(16) NOT NULL CHECK (applies_to IN ('STUDENT', 'EMPLOYEE')),
  is_active BOOLEAN NOT NULL DEFAULT true,
  deleted_at TIMESTAMPTZ,
  CHECK (
    (consumes_quota = true AND annual_quota IS NOT NULL)
    OR (consumes_quota = false AND annual_quota IS NULL)
  )
);

CREATE UNIQUE INDEX leave_types_code_active_key
  ON leave_types (code)
  WHERE deleted_at IS NULL;

CREATE TABLE leave_requests (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  requester_id UUID NOT NULL,
  leave_type_id UUID NOT NULL REFERENCES leave_types(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  start_date DATE NOT NULL,
  end_date DATE NOT NULL CHECK (end_date >= start_date),
  reason TEXT NOT NULL,
  document_file_id UUID,
  status VARCHAR(16) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'APPROVED', 'REJECTED', 'WITHDRAWN')),
  approver_id UUID,
  decided_at TIMESTAMPTZ,
  decision_reason VARCHAR(255),
  working_day_count INTEGER NOT NULL CHECK (working_day_count > 0),
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX leave_requests_requester_status_idx
  ON leave_requests (requester_id, status);

CREATE INDEX leave_requests_status_idx
  ON leave_requests (status);

CREATE INDEX leave_requests_leave_type_id_idx
  ON leave_requests (leave_type_id);

CREATE TABLE leave_days (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  leave_request_id UUID NOT NULL REFERENCES leave_requests(id) ON DELETE CASCADE ON UPDATE CASCADE,
  date DATE NOT NULL
);

CREATE UNIQUE INDEX leave_days_request_id_date_key
  ON leave_days (leave_request_id, date);

CREATE INDEX leave_days_date_idx
  ON leave_days (date);

CREATE TABLE leave_balances (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL,
  leave_type_id UUID NOT NULL REFERENCES leave_types(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  year INTEGER NOT NULL CHECK (year BETWEEN 2000 AND 2100),
  quota INTEGER NOT NULL CHECK (quota >= 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX leave_balances_user_type_year_key
  ON leave_balances (user_id, leave_type_id, year);

CREATE TABLE daily_presences (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL,
  subject_type VARCHAR(16) NOT NULL CHECK (subject_type IN ('STUDENT', 'EMPLOYEE')),
  date DATE NOT NULL,
  check_in_at TIMESTAMPTZ,
  check_out_at TIMESTAMPTZ,
  check_in_source VARCHAR(16) CHECK (check_in_source IS NULL OR check_in_source IN ('SCAN', 'MANUAL')),
  check_out_source VARCHAR(16) CHECK (check_out_source IS NULL OR check_out_source IN ('SCAN', 'MANUAL')),
  status VARCHAR(16) NOT NULL CHECK (status IN ('PRESENT', 'LATE', 'ABSENT', 'ON_LEAVE', 'OFFICIAL_DUTY', 'NOT_EXPECTED')),
  status_source VARCHAR(16) NOT NULL DEFAULT 'SCAN' CHECK (status_source IN ('SCAN', 'MANUAL')),
  late_minutes INTEGER NOT NULL DEFAULT 0 CHECK (late_minutes >= 0),
  early_leave_minutes INTEGER NOT NULL DEFAULT 0 CHECK (early_leave_minutes >= 0),
  work_pattern_id UUID REFERENCES work_patterns(id) ON DELETE SET NULL ON UPDATE CASCADE,
  leave_request_id UUID REFERENCES leave_requests(id) ON DELETE SET NULL ON UPDATE CASCADE,
  note TEXT,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX daily_presences_user_date_key
  ON daily_presences (user_id, date)
  WHERE deleted_at IS NULL;

CREATE INDEX daily_presences_date_subject_type_idx
  ON daily_presences (date, subject_type);

CREATE INDEX daily_presences_user_date_idx
  ON daily_presences (user_id, date);

CREATE TABLE presence_corrections (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  daily_presence_id UUID NOT NULL REFERENCES daily_presences(id) ON DELETE CASCADE ON UPDATE CASCADE,
  field VARCHAR(40) NOT NULL CHECK (field IN ('checkInAt', 'checkOutAt', 'status', 'note')),
  previous_value VARCHAR(500),
  new_value VARCHAR(500),
  reason VARCHAR(255) NOT NULL,
  actor_id UUID NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX presence_corrections_daily_presence_id_idx
  ON presence_corrections (daily_presence_id);

CREATE TABLE attendance_periods (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  year INTEGER NOT NULL CHECK (year BETWEEN 2000 AND 2100),
  month INTEGER NOT NULL CHECK (month BETWEEN 1 AND 12),
  status VARCHAR(16) NOT NULL DEFAULT 'OPEN' CHECK (status IN ('OPEN', 'CLOSED')),
  closed_at TIMESTAMPTZ,
  closed_by UUID,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX attendance_periods_year_month_key
  ON attendance_periods (year, month);

INSERT INTO leave_types (code, name, treatment, consumes_quota, annual_quota, requires_document, applies_to, is_active)
SELECT v.code, v.name, v.treatment, v.consumes_quota, v.annual_quota, v.requires_document, v.applies_to, true
FROM (VALUES
  ('SICK', 'Sakit', 'ON_LEAVE', false, NULL::INTEGER, true, 'EMPLOYEE'),
  ('PERMIT', 'Izin', 'ON_LEAVE', false, NULL::INTEGER, false, 'EMPLOYEE'),
  ('ANNUAL', 'Cuti Tahunan', 'ON_LEAVE', true, 12, false, 'EMPLOYEE'),
  ('MATERNITY', 'Cuti Melahirkan', 'ON_LEAVE', false, NULL::INTEGER, true, 'EMPLOYEE'),
  ('OFFICIAL_DUTY', 'Dinas Luar', 'OFFICIAL_DUTY', false, NULL::INTEGER, true, 'EMPLOYEE'),
  ('STUDENT_SICK', 'Sakit', 'ON_LEAVE', false, NULL::INTEGER, false, 'STUDENT'),
  ('STUDENT_PERMIT', 'Izin', 'ON_LEAVE', false, NULL::INTEGER, false, 'STUDENT'),
  ('STUDENT_DISPENSATION', 'Dispensasi', 'OFFICIAL_DUTY', false, NULL::INTEGER, false, 'STUDENT')
) AS v(code, name, treatment, consumes_quota, annual_quota, requires_document, applies_to)
WHERE NOT EXISTS (
  SELECT 1
  FROM leave_types lt
  WHERE lt.code = v.code AND lt.deleted_at IS NULL
);
