CREATE TABLE counseling_attachments (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  owner_module VARCHAR(30) NOT NULL,
  storage_key VARCHAR(500) NOT NULL UNIQUE,
  original_name VARCHAR(255) NOT NULL,
  mime_type VARCHAR(100) NOT NULL,
  size_bytes BIGINT NOT NULL CHECK (size_bytes > 0),
  sha256 CHAR(64) NOT NULL,
  uploaded_by_user_id UUID NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE TABLE counseling_sequence_counters (
  scope VARCHAR(40) NOT NULL,
  year INT NOT NULL,
  last_number INT NOT NULL DEFAULT 0 CHECK (last_number >= 0),
  PRIMARY KEY (scope, year)
);

CREATE TABLE ethics_rules (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(40) NOT NULL,
  article VARCHAR(80) NOT NULL,
  title VARCHAR(200) NOT NULL,
  description TEXT NOT NULL,
  severity VARCHAR(20) NOT NULL CHECK (severity IN ('LIGHT', 'MODERATE', 'SEVERE')),
  points INT NOT NULL DEFAULT 0 CHECK (points >= 0),
  default_sanction VARCHAR(300) NULL,
  is_active BOOLEAN NOT NULL DEFAULT TRUE,
  sort_order INT NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX ethics_rules_active_code_key
  ON ethics_rules (code)
  WHERE deleted_at IS NULL;

CREATE INDEX ethics_rules_active_sort_idx
  ON ethics_rules (is_active, sort_order, id)
  WHERE deleted_at IS NULL;

CREATE TABLE student_incidents (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  kind VARCHAR(20) NOT NULL CHECK (kind IN ('VIOLATION', 'TARDINESS')),
  student_id UUID NOT NULL,
  student_user_id UUID NOT NULL,
  student_nis_snapshot VARCHAR(30) NULL,
  student_name_snapshot VARCHAR(150) NOT NULL,
  classroom_id UUID NULL,
  classroom_name_snapshot VARCHAR(80) NULL,
  semester_id UUID NULL,
  ethics_rule_id UUID NULL REFERENCES ethics_rules(id),
  occurred_on DATE NOT NULL,
  occurred_time VARCHAR(5) NULL,
  severity VARCHAR(20) NOT NULL CHECK (severity IN ('LIGHT', 'MODERATE', 'SEVERE')),
  points INT NOT NULL DEFAULT 0 CHECK (points >= 0),
  summary VARCHAR(300) NOT NULL,
  chronology TEXT NULL,
  location VARCHAR(150) NULL,
  action_taken TEXT NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'OPEN' CHECK (status IN ('OPEN', 'FOLLOW_UP', 'RESOLVED')),
  reported_by_user_id UUID NOT NULL,
  recorded_by_user_id UUID NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX student_incidents_student_idx
  ON student_incidents (student_id, occurred_on DESC, id)
  WHERE deleted_at IS NULL;

CREATE INDEX student_incidents_kind_occurred_idx
  ON student_incidents (kind, occurred_on DESC, id)
  WHERE deleted_at IS NULL;

CREATE INDEX student_incidents_semester_idx
  ON student_incidents (semester_id, status)
  WHERE deleted_at IS NULL;

CREATE TABLE incident_evidences (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  incident_id UUID NOT NULL REFERENCES student_incidents(id) ON DELETE CASCADE,
  attachment_id UUID NOT NULL REFERENCES counseling_attachments(id),
  caption VARCHAR(255) NULL,
  sort_order INT NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX incident_evidences_incident_idx
  ON incident_evidences (incident_id, sort_order, id);

CREATE INDEX incident_evidences_attachment_idx
  ON incident_evidences (attachment_id);

CREATE TABLE counseling_cases (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  case_number VARCHAR(40) NOT NULL UNIQUE,
  student_id UUID NOT NULL,
  student_user_id UUID NOT NULL,
  student_nis_snapshot VARCHAR(30) NULL,
  student_name_snapshot VARCHAR(150) NOT NULL,
  classroom_id UUID NULL,
  classroom_name_snapshot VARCHAR(80) NULL,
  semester_id UUID NULL,
  category VARCHAR(30) NOT NULL CHECK (category IN ('PERSONAL', 'SOCIAL', 'LEARNING', 'WORSHIP_MORAL', 'DISCIPLINE', 'CAREER')),
  source VARCHAR(30) NOT NULL CHECK (source IN ('STUDENT_AFFAIRS', 'COUNSELOR_INITIATIVE', 'HOMEROOM_REFERRAL', 'PARENT_REQUEST', 'STUDENT_REQUEST')),
  title VARCHAR(200) NOT NULL,
  summary TEXT NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'OPEN' CHECK (status IN ('OPEN', 'IN_PROGRESS', 'MONITORING', 'RESOLVED', 'CLOSED')),
  assigned_counselor_user_id UUID NULL,
  opened_on DATE NOT NULL,
  closed_on DATE NULL,
  created_by_user_id UUID NOT NULL,
  updated_by_user_id UUID NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX counseling_cases_student_idx
  ON counseling_cases (student_id, opened_on DESC, id)
  WHERE deleted_at IS NULL;

CREATE INDEX counseling_cases_status_idx
  ON counseling_cases (status, semester_id)
  WHERE deleted_at IS NULL;

CREATE TABLE counseling_case_incidents (
  case_id UUID NOT NULL REFERENCES counseling_cases(id) ON DELETE CASCADE,
  incident_id UUID NOT NULL REFERENCES student_incidents(id) ON DELETE CASCADE,
  PRIMARY KEY (case_id, incident_id)
);

CREATE INDEX counseling_case_incidents_incident_idx
  ON counseling_case_incidents (incident_id);

CREATE TABLE counseling_sessions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  case_id UUID NOT NULL REFERENCES counseling_cases(id) ON DELETE CASCADE,
  session_date DATE NOT NULL,
  session_time VARCHAR(5) NULL,
  method VARCHAR(30) NOT NULL CHECK (method IN ('INDIVIDUAL', 'GROUP', 'MEDIATION', 'PARENT_CONSULTATION', 'HOME_VISIT')),
  location VARCHAR(150) NULL,
  attendees_summary VARCHAR(300) NULL,
  confidential_notes TEXT NOT NULL,
  assessment TEXT NULL,
  action_plan TEXT NULL,
  next_follow_up_date DATE NULL,
  counselor_user_id UUID NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX counseling_sessions_case_idx
  ON counseling_sessions (case_id, session_date DESC, id)
  WHERE deleted_at IS NULL;

CREATE TABLE counseling_letter_settings (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  key VARCHAR(40) NOT NULL UNIQUE DEFAULT 'default',
  institution_code VARCHAR(40) NOT NULL DEFAULT 'MTs-241',
  academic_year_code VARCHAR(20) NOT NULL DEFAULT '26.27',
  number_pattern VARCHAR(120) NOT NULL DEFAULT '{seq}/{inst}/{code}/{romanMonth}/{year}',
  default_city VARCHAR(80) NOT NULL DEFAULT 'Bandung',
  arabic_institution_name VARCHAR(200) NOT NULL,
  institution_title VARCHAR(200) NOT NULL,
  address_lines TEXT NOT NULL,
  phone VARCHAR(40) NULL,
  email VARCHAR(150) NULL,
  accreditation_bar VARCHAR(255) NULL,
  closing_motto_arabic TEXT NOT NULL,
  logo_attachment_id UUID NULL REFERENCES counseling_attachments(id),
  stamp_attachment_id UUID NULL REFERENCES counseling_attachments(id),
  updated_by_user_id UUID NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO counseling_letter_settings (
  key,
  institution_code,
  academic_year_code,
  number_pattern,
  default_city,
  arabic_institution_name,
  institution_title,
  address_lines,
  closing_motto_arabic
) VALUES (
  'default',
  'MTs-241',
  '26.27',
  '{seq}/{inst}/{code}/{romanMonth}/{year}',
  'Bandung',
  'المدرسة الثانوية برساتوان إسلام ٢٤١ الإخلاص',
  'MADRASAH TSANAWIYAH PERSIS 241 AL-IKHLASH',
  'Bandung, Jawa Barat',
  'اللَّهُ يَأْخُذُ بِأَيْدِيْنَا إِلَى مَا فِيْهِ خَيْرٌ لِلْإِسْلاَمِ وَ الْمُسْلِمِيْن'
) ON CONFLICT (key) DO NOTHING;

CREATE TABLE counseling_signers (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  employee_id UUID NULL,
  user_id UUID NULL,
  name VARCHAR(150) NOT NULL,
  title VARCHAR(150) NOT NULL,
  nip VARCHAR(50) NULL,
  role_slot VARCHAR(30) NOT NULL CHECK (role_slot IN ('PRINCIPAL', 'STUDENT_AFFAIRS', 'COUNSELOR', 'OTHER')),
  signature_attachment_id UUID NULL REFERENCES counseling_attachments(id),
  is_default BOOLEAN NOT NULL DEFAULT FALSE,
  is_active BOOLEAN NOT NULL DEFAULT TRUE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX counseling_signers_default_slot_key
  ON counseling_signers (role_slot)
  WHERE is_default = TRUE AND deleted_at IS NULL;

CREATE TABLE student_activities (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  title VARCHAR(200) NOT NULL,
  category VARCHAR(30) NOT NULL CHECK (category IN ('LDKS', 'MABIT', 'MATSAMA', 'TAHFIDZ', 'COMPETITION', 'SOCIAL', 'OTHER')),
  semester_id UUID NULL,
  academic_year_label VARCHAR(30) NULL,
  start_date DATE NOT NULL,
  end_date DATE NOT NULL CHECK (end_date >= start_date),
  location VARCHAR(200) NULL,
  pic_user_id UUID NULL,
  pic_name_snapshot VARCHAR(150) NULL,
  participant_count INT NULL CHECK (participant_count IS NULL OR participant_count >= 0),
  status VARCHAR(20) NOT NULL DEFAULT 'PLANNED' CHECK (status IN ('PLANNED', 'ONGOING', 'COMPLETED', 'ARCHIVED')),
  summary TEXT NULL,
  created_by_user_id UUID NOT NULL,
  updated_by_user_id UUID NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX student_activities_dates_idx
  ON student_activities (start_date DESC, id)
  WHERE deleted_at IS NULL;

CREATE INDEX student_activities_semester_status_idx
  ON student_activities (semester_id, status)
  WHERE deleted_at IS NULL;

CREATE TABLE activity_documents (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  activity_id UUID NOT NULL REFERENCES student_activities(id) ON DELETE CASCADE,
  attachment_id UUID NOT NULL REFERENCES counseling_attachments(id),
  doc_type VARCHAR(30) NOT NULL CHECK (doc_type IN ('PROPOSAL', 'RUNDOWN', 'ATTENDANCE_LIST', 'MATERIAL', 'RAB', 'LPJ', 'PHOTO', 'LETTER', 'OTHER')),
  title VARCHAR(200) NOT NULL,
  notes VARCHAR(300) NULL,
  sort_order INT NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX activity_documents_activity_idx
  ON activity_documents (activity_id, sort_order, id);

CREATE INDEX activity_documents_attachment_idx
  ON activity_documents (attachment_id);

CREATE TABLE counseling_letters (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  letter_type VARCHAR(30) NOT NULL CHECK (letter_type IN ('PARENT_SUMMONS', 'WARNING_LETTER', 'STATEMENT_LETTER', 'DISPENSATION', 'ATTENDANCE_NOTICE')),
  warning_level SMALLINT NULL CHECK (warning_level IS NULL OR warning_level BETWEEN 1 AND 3),
  status VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'ISSUED', 'SIGNED_ARCHIVED', 'VOID')),
  semester_id UUID NULL,
  academic_year_label VARCHAR(30) NULL,
  letter_year INT NOT NULL,
  sequence_number INT NULL,
  letter_number VARCHAR(120) UNIQUE NULL,
  letter_date DATE NOT NULL,
  city VARCHAR(80) NOT NULL,
  subject VARCHAR(300) NOT NULL,
  attachment_label VARCHAR(100) NOT NULL DEFAULT '-',
  subject_kind VARCHAR(20) NOT NULL CHECK (subject_kind IN ('STUDENT', 'EXTERNAL_PERSON')),
  student_id UUID NULL,
  student_user_id UUID NULL,
  student_nis_snapshot VARCHAR(30) NULL,
  student_name_snapshot VARCHAR(150) NULL,
  classroom_name_snapshot VARCHAR(80) NULL,
  birth_place_date_snapshot VARCHAR(120) NULL,
  parent_name_snapshot VARCHAR(150) NULL,
  recipient_name VARCHAR(200) NULL,
  recipient_address VARCHAR(255) NULL,
  details_json JSONB NOT NULL DEFAULT '{}'::jsonb,
  body_text TEXT NOT NULL,
  incident_id UUID NULL REFERENCES student_incidents(id),
  case_id UUID NULL REFERENCES counseling_cases(id),
  activity_id UUID NULL REFERENCES student_activities(id),
  primary_signer_id UUID NULL REFERENCES counseling_signers(id),
  secondary_signer_id UUID NULL REFERENCES counseling_signers(id),
  include_student_signature BOOLEAN NOT NULL DEFAULT FALSE,
  include_parent_signature BOOLEAN NOT NULL DEFAULT FALSE,
  use_digital_signature BOOLEAN NOT NULL DEFAULT FALSE,
  use_digital_stamp BOOLEAN NOT NULL DEFAULT FALSE,
  letterhead_snapshot JSONB NULL,
  signers_snapshot JSONB NULL,
  signed_archive_attachment_id UUID NULL REFERENCES counseling_attachments(id),
  issued_at TIMESTAMPTZ NULL,
  issued_by_user_id UUID NULL,
  voided_at TIMESTAMPTZ NULL,
  voided_by_user_id UUID NULL,
  void_reason VARCHAR(300) NULL,
  notes TEXT NULL,
  created_by_user_id UUID NOT NULL,
  updated_by_user_id UUID NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX counseling_letters_type_year_seq_key
  ON counseling_letters (letter_type, letter_year, sequence_number)
  WHERE sequence_number IS NOT NULL;

CREATE INDEX counseling_letters_type_status_idx
  ON counseling_letters (letter_type, status, letter_year)
  WHERE deleted_at IS NULL;

CREATE INDEX counseling_letters_student_idx
  ON counseling_letters (student_id, letter_date DESC, id)
  WHERE deleted_at IS NULL;

CREATE INDEX counseling_letters_semester_idx
  ON counseling_letters (semester_id, status)
  WHERE deleted_at IS NULL;

CREATE INDEX counseling_letters_activity_idx
  ON counseling_letters (activity_id)
  WHERE activity_id IS NOT NULL AND deleted_at IS NULL;

CREATE TABLE counseling_letter_subjects (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  letter_id UUID NOT NULL REFERENCES counseling_letters(id) ON DELETE CASCADE,
  student_id UUID NULL,
  student_user_id UUID NULL,
  student_nis_snapshot VARCHAR(30) NULL,
  name_snapshot VARCHAR(150) NOT NULL,
  class_or_role_snapshot VARCHAR(100) NULL,
  institution_snapshot VARCHAR(200) NULL,
  sort_order INT NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX counseling_letter_subjects_letter_idx
  ON counseling_letter_subjects (letter_id, sort_order, id);

CREATE INDEX counseling_letter_subjects_student_idx
  ON counseling_letter_subjects (student_id)
  WHERE student_id IS NOT NULL;

CREATE TABLE counseling_letter_attachments (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  letter_id UUID NOT NULL REFERENCES counseling_letters(id) ON DELETE CASCADE,
  attachment_id UUID NOT NULL REFERENCES counseling_attachments(id),
  source_incident_evidence_id UUID NULL REFERENCES incident_evidences(id) ON DELETE SET NULL,
  label VARCHAR(200) NOT NULL,
  include_in_print BOOLEAN NOT NULL DEFAULT TRUE,
  sort_order INT NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX counseling_letter_attachments_letter_idx
  ON counseling_letter_attachments (letter_id, sort_order, id);

CREATE INDEX counseling_letter_attachments_attachment_idx
  ON counseling_letter_attachments (attachment_id);

CREATE INDEX counseling_letter_attachments_evidence_idx
  ON counseling_letter_attachments (source_incident_evidence_id)
  WHERE source_incident_evidence_id IS NOT NULL;

CREATE TABLE student_gate_passes (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  pass_number VARCHAR(40) NOT NULL UNIQUE,
  student_id UUID NOT NULL,
  student_user_id UUID NOT NULL,
  student_nis_snapshot VARCHAR(30) NULL,
  student_name_snapshot VARCHAR(150) NOT NULL,
  classroom_id UUID NULL,
  classroom_name_snapshot VARCHAR(80) NULL,
  semester_id UUID NULL,
  pass_date DATE NOT NULL,
  direction VARCHAR(20) NOT NULL CHECK (direction IN ('EXIT_RETURN', 'EXIT_EARLY')),
  reason_category VARCHAR(30) NOT NULL CHECK (reason_category IN ('ILLNESS', 'FAMILY', 'COMPETITION', 'SCHOOL_DUTY', 'OTHER')),
  reason TEXT NOT NULL,
  departure_time VARCHAR(5) NOT NULL,
  expected_return_time VARCHAR(5) NULL,
  actual_return_time VARCHAR(5) NULL,
  pickup_person_name VARCHAR(150) NULL,
  pickup_person_relation VARCHAR(60) NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'OUT' CHECK (status IN ('OUT', 'RETURNED', 'COMPLETED', 'CANCELLED')),
  approved_by_user_id UUID NOT NULL,
  notes TEXT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX student_gate_passes_student_idx
  ON student_gate_passes (student_id, pass_date DESC, id)
  WHERE deleted_at IS NULL;

CREATE INDEX student_gate_passes_date_status_idx
  ON student_gate_passes (pass_date DESC, status)
  WHERE deleted_at IS NULL;
