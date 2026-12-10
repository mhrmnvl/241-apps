CREATE TABLE files (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  category_id UUID,
  uploaded_by UUID,
  application_id UUID,
  filename VARCHAR(255) NOT NULL,
  original_name VARCHAR(255) NOT NULL,
  mime_type VARCHAR(100) NOT NULL,
  size_bytes INTEGER NOT NULL CHECK (size_bytes > 0),
  storage_key VARCHAR(500) NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ
);

CREATE INDEX files_category_id_idx ON files (category_id);
CREATE INDEX files_application_id_idx ON files (application_id);

CREATE TABLE admission_waves (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(100) NOT NULL,
  code VARCHAR(30) NOT NULL,
  academic_year_id UUID NOT NULL,
  start_date DATE NOT NULL,
  end_date DATE NOT NULL,
  quota INTEGER NOT NULL CHECK (quota > 0),
  registration_fee BIGINT NOT NULL CHECK (registration_fee >= 0),
  description TEXT,
  is_active BOOLEAN NOT NULL DEFAULT true,
  last_registration_seq INTEGER NOT NULL DEFAULT 0 CHECK (last_registration_seq >= 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ,
  CONSTRAINT admission_waves_date_range_chk CHECK (end_date > start_date)
);

CREATE UNIQUE INDEX admission_waves_code_key ON admission_waves (code);
CREATE INDEX admission_waves_academic_year_id_idx ON admission_waves (academic_year_id);
CREATE INDEX admission_waves_is_active_idx ON admission_waves (is_active);

CREATE TABLE admission_applications (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL,
  wave_id UUID NOT NULL REFERENCES admission_waves(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  registration_number VARCHAR(30) NOT NULL,
  status VARCHAR(30) NOT NULL DEFAULT 'DRAFT' CHECK (status IN (
    'DRAFT', 'SUBMITTED', 'REVISION_NEEDED', 'VERIFIED',
    'ACCEPTED', 'ENROLLING', 'REJECTED', 'ENROLLED'
  )),
  admission_type VARCHAR(20) CHECK (admission_type IS NULL OR admission_type IN ('NEW', 'TRANSFER')),
  target_grade_id UUID,
  target_grade_level INTEGER,
  nis VARCHAR(20),
  full_name VARCHAR(100) NOT NULL,
  nickname VARCHAR(50),
  gender VARCHAR(10) CHECK (gender IS NULL OR gender IN ('MALE', 'FEMALE')),
  birth_place VARCHAR(100),
  birth_date DATE,
  nik VARCHAR(16),
  nisn VARCHAR(20),
  religion_id UUID,
  phone VARCHAR(15),
  email VARCHAR(255),
  child_order INTEGER,
  sibling_count INTEGER,
  street VARCHAR(255),
  rt VARCHAR(5),
  rw VARCHAR(5),
  village VARCHAR(100),
  district VARCHAR(100),
  city VARCHAR(100),
  province VARCHAR(100),
  postal_code VARCHAR(10),
  province_code VARCHAR(13),
  regency_code VARCHAR(13),
  district_code VARCHAR(13),
  village_code VARCHAR(13),
  hobby VARCHAR(100),
  aspiration VARCHAR(100),
  financing_source_id UUID,
  disability_type_id UUID,
  special_need_id UUID,
  student_residence_id UUID,
  travel_distance_id UUID,
  travel_time_id UUID,
  transportation_id UUID,
  previous_school_name VARCHAR(200),
  previous_school_npsn VARCHAR(20),
  previous_school_address VARCHAR(255),
  graduation_year INTEGER,
  submitted_at TIMESTAMPTZ,
  revision_note TEXT,
  verified_by_id UUID,
  verified_at TIMESTAMPTZ,
  decided_by_id UUID,
  decided_at TIMESTAMPTZ,
  decision_note TEXT,
  enrolled_student_id UUID,
  enrolled_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX admission_applications_user_id_key ON admission_applications (user_id);
CREATE UNIQUE INDEX admission_applications_registration_number_key ON admission_applications (registration_number);
CREATE UNIQUE INDEX admission_applications_nis_key ON admission_applications (nis) WHERE nis IS NOT NULL;
CREATE UNIQUE INDEX admission_applications_enrolled_student_id_key ON admission_applications (enrolled_student_id) WHERE enrolled_student_id IS NOT NULL;
CREATE INDEX admission_applications_status_idx ON admission_applications (status);
CREATE INDEX admission_applications_wave_id_idx ON admission_applications (wave_id);
CREATE INDEX admission_applications_nik_idx ON admission_applications (nik) WHERE nik IS NOT NULL AND deleted_at IS NULL;

CREATE TABLE admission_application_parents (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  application_id UUID NOT NULL REFERENCES admission_applications(id) ON DELETE CASCADE ON UPDATE CASCADE,
  relation VARCHAR(20) NOT NULL CHECK (relation IN ('FATHER', 'MOTHER', 'GUARDIAN')),
  name VARCHAR(100) NOT NULL,
  nik VARCHAR(16),
  birth_place VARCHAR(100),
  birth_date DATE,
  phone VARCHAR(15),
  occupation_id UUID,
  education_id UUID,
  income_range_id UUID,
  life_status_id UUID,
  domicile_id UUID,
  residence_id UUID,
  same_address_as_student BOOLEAN NOT NULL DEFAULT true,
  street VARCHAR(255),
  rt VARCHAR(5),
  rw VARCHAR(5),
  village VARCHAR(100),
  district VARCHAR(100),
  city VARCHAR(100),
  province VARCHAR(100),
  postal_code VARCHAR(10),
  province_code VARCHAR(13),
  regency_code VARCHAR(13),
  district_code VARCHAR(13),
  village_code VARCHAR(13),
  is_primary BOOLEAN NOT NULL DEFAULT false,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (application_id, relation)
);

CREATE TABLE admission_achievements (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  application_id UUID NOT NULL REFERENCES admission_applications(id) ON DELETE CASCADE ON UPDATE CASCADE,
  sort_order INTEGER NOT NULL DEFAULT 0,
  year INTEGER NOT NULL,
  competition_name VARCHAR(150) NOT NULL,
  competition_field_id UUID,
  organizer VARCHAR(150),
  competition_level_id UUID,
  rank VARCHAR(50),
  file_id UUID REFERENCES files(id) ON DELETE SET NULL ON UPDATE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX admission_achievements_application_id_idx ON admission_achievements (application_id);

CREATE TABLE admission_scholarships (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  application_id UUID NOT NULL REFERENCES admission_applications(id) ON DELETE CASCADE ON UPDATE CASCADE,
  sort_order INTEGER NOT NULL DEFAULT 0,
  year INTEGER NOT NULL,
  category_id UUID,
  scholarship_name VARCHAR(150) NOT NULL,
  provider_name VARCHAR(150),
  provider_type_id UUID,
  duration VARCHAR(50),
  kip_number VARCHAR(30),
  amount BIGINT CHECK (amount IS NULL OR amount >= 0),
  file_id UUID REFERENCES files(id) ON DELETE SET NULL ON UPDATE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX admission_scholarships_application_id_idx ON admission_scholarships (application_id);

CREATE TABLE admission_document_types (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(30) NOT NULL UNIQUE,
  name VARCHAR(100) NOT NULL,
  is_required BOOLEAN NOT NULL DEFAULT true,
  requirement VARCHAR(20) NOT NULL DEFAULT 'REQUIRED' CHECK (requirement IN ('REQUIRED', 'LATER', 'OPTIONAL')),
  late_due_months INTEGER CHECK (late_due_months IS NULL OR (late_due_months BETWEEN 1 AND 12)),
  sort_order INTEGER NOT NULL DEFAULT 0,
  is_active BOOLEAN NOT NULL DEFAULT true,
  CONSTRAINT admission_document_types_late_due_chk CHECK (
    (requirement = 'LATER' AND late_due_months IS NOT NULL)
    OR (requirement <> 'LATER' AND late_due_months IS NULL)
  ),
  CONSTRAINT admission_document_types_required_sync_chk CHECK (is_required = (requirement = 'REQUIRED'))
);

CREATE TABLE admission_documents (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  application_id UUID NOT NULL REFERENCES admission_applications(id) ON DELETE CASCADE ON UPDATE CASCADE,
  document_type_id UUID NOT NULL REFERENCES admission_document_types(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  file_id UUID NOT NULL REFERENCES files(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  status VARCHAR(20) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'APPROVED', 'REJECTED')),
  note TEXT,
  verified_by_id UUID,
  verified_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (application_id, document_type_id)
);

CREATE TABLE admission_bank_accounts (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  bank_name VARCHAR(100) NOT NULL,
  account_number VARCHAR(30) NOT NULL,
  account_holder VARCHAR(100) NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  is_active BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ
);

CREATE TABLE admission_payments (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  application_id UUID NOT NULL UNIQUE REFERENCES admission_applications(id) ON DELETE CASCADE ON UPDATE CASCADE,
  amount BIGINT NOT NULL CHECK (amount >= 0),
  bank_name VARCHAR(100),
  sender_account_name VARCHAR(100),
  transfer_date DATE,
  proof_file_id UUID REFERENCES files(id) ON DELETE SET NULL ON UPDATE CASCADE,
  bank_account_id UUID REFERENCES admission_bank_accounts(id) ON DELETE SET NULL ON UPDATE CASCADE,
  status VARCHAR(20) NOT NULL DEFAULT 'UNPAID' CHECK (status IN ('UNPAID', 'PENDING', 'VERIFIED', 'REJECTED')),
  note TEXT,
  verified_by_id UUID,
  verified_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX admission_payments_status_updated_at_idx ON admission_payments (status, updated_at);

CREATE TABLE admission_announcements (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  wave_id UUID REFERENCES admission_waves(id) ON DELETE SET NULL ON UPDATE CASCADE,
  title VARCHAR(200) NOT NULL,
  content TEXT NOT NULL,
  is_published BOOLEAN NOT NULL DEFAULT false,
  published_at TIMESTAMPTZ,
  created_by_id UUID,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ
);

CREATE INDEX admission_announcements_is_published_idx ON admission_announcements (is_published);

CREATE TABLE admission_notifications (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  application_id UUID NOT NULL REFERENCES admission_applications(id) ON DELETE CASCADE ON UPDATE CASCADE,
  type VARCHAR(20) NOT NULL CHECK (type IN ('STATUS_CHANGE', 'DOCUMENT', 'PAYMENT', 'ANNOUNCEMENT', 'GENERAL')),
  title VARCHAR(200) NOT NULL,
  message TEXT NOT NULL,
  read_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX admission_notifications_application_id_read_at_idx ON admission_notifications (application_id, read_at);

CREATE TABLE admission_nis_locks (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  academic_year_id UUID NOT NULL UNIQUE,
  locked_by_id UUID NOT NULL,
  locked_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE admission_downloads (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  title VARCHAR(100) NOT NULL,
  description VARCHAR(255),
  file_key VARCHAR(255) NOT NULL,
  file_name VARCHAR(255) NOT NULL,
  size_bytes INTEGER NOT NULL CHECK (size_bytes > 0),
  sort_order INTEGER NOT NULL DEFAULT 0,
  is_active BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE admission_landing_sections (
  key VARCHAR(20) PRIMARY KEY CHECK (key IN ('hero', 'life', 'info', 'steps', 'faq', 'stories', 'closing')),
  published JSONB,
  draft JSONB,
  published_at TIMESTAMPTZ,
  published_by_id UUID,
  draft_updated_at TIMESTAMPTZ,
  draft_updated_by_id UUID
);

CREATE TABLE admission_landing_images (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  file_key VARCHAR(255) NOT NULL,
  mime_type VARCHAR(50) NOT NULL DEFAULT 'image/webp' CHECK (mime_type IN ('image/jpeg', 'image/png', 'image/webp')),
  width INTEGER NOT NULL CHECK (width > 0),
  height INTEGER NOT NULL CHECK (height > 0),
  size_bytes INTEGER NOT NULL CHECK (size_bytes > 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  created_by_id UUID NOT NULL
);

INSERT INTO admission_document_types (code, name, is_required, requirement, late_due_months, sort_order, is_active)
VALUES
  ('FAMILY_CARD', 'Kartu Keluarga', true, 'REQUIRED', NULL, 1, true),
  ('BIRTH_CERTIFICATE', 'Akta Kelahiran', true, 'REQUIRED', NULL, 2, true),
  ('PHOTO', 'Pas Foto 3×4', true, 'REQUIRED', NULL, 3, true),
  ('GRADUATION_CERTIFICATE', 'Ijazah/SKL SD/MI', false, 'OPTIONAL', NULL, 4, true),
  ('REPORT_CARD', 'Rapor Kelas 5–6', false, 'OPTIONAL', NULL, 5, true),
  ('SOCIAL_AID_CARD', 'KIP/PKH/KKS', false, 'OPTIONAL', NULL, 6, true),
  ('PARENT_ID_CARD', 'KTP Orang Tua/Wali', false, 'OPTIONAL', NULL, 7, true)
ON CONFLICT (code) DO NOTHING;
