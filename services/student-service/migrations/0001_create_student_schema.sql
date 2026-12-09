CREATE TABLE students (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL CONSTRAINT students_user_id_key UNIQUE,
  nis VARCHAR(20) NOT NULL DEFAULT '',
  nisn VARCHAR(20) NOT NULL DEFAULT '',
  status VARCHAR(16) NOT NULL DEFAULT 'ACTIVE'
    CHECK (status IN ('ACTIVE', 'TRANSFERRED', 'DROPPED', 'GRADUATED')),
  grade_id UUID NULL,
  child_order INTEGER NULL
    CHECK (child_order IS NULL OR (child_order >= 1 AND child_order <= 30)),
  sibling_count INTEGER NULL
    CHECK (sibling_count IS NULL OR (sibling_count >= 0 AND sibling_count <= 30)),
  family_status VARCHAR(16) NULL
    CHECK (family_status IS NULL OR family_status IN ('BIOLOGICAL', 'STEP', 'ADOPTED')),
  previous_school_name VARCHAR(200) NULL,
  previous_school_npsn VARCHAR(20) NULL,
  previous_school_address VARCHAR(255) NULL,
  admitted_at DATE NULL,
  admitted_grade_id UUID NULL,
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX students_nis_active_key
  ON students (nis)
  WHERE deleted_at IS NULL AND nis <> '';

CREATE UNIQUE INDEX students_nisn_active_key
  ON students (nisn)
  WHERE deleted_at IS NULL AND nisn <> '';

CREATE INDEX students_status_idx
  ON students (status);

CREATE INDEX students_grade_id_idx
  ON students (grade_id);

CREATE TABLE student_participant_numbers (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  student_id UUID NOT NULL REFERENCES students(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  semester_id UUID NOT NULL,
  grade_level INTEGER NOT NULL,
  ordinal INTEGER NOT NULL,
  number VARCHAR(20) NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT student_participant_numbers_semester_grade_ordinal_key
    UNIQUE (semester_id, grade_level, ordinal),
  CONSTRAINT student_participant_numbers_semester_student_key
    UNIQUE (semester_id, student_id)
);

CREATE INDEX student_participant_numbers_student_id_idx
  ON student_participant_numbers (student_id);

CREATE TABLE parents (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(100) NOT NULL,
  nik VARCHAR(16) NOT NULL,
  birth_place VARCHAR(100) NOT NULL,
  birth_date DATE NOT NULL,
  email VARCHAR(255) NULL,
  phone VARCHAR(15) NULL,
  occupation_id UUID NOT NULL,
  education_id UUID NULL,
  income VARCHAR(24) NULL
    CHECK (income IS NULL OR income IN (
      'BELOW_500K',
      'BETWEEN_500K_1M',
      'BETWEEN_1M_2M',
      'BETWEEN_2M_3M',
      'ABOVE_3M'
    )),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX parents_nik_active_key
  ON parents (nik)
  WHERE deleted_at IS NULL;

CREATE INDEX parents_occupation_id_idx
  ON parents (occupation_id);

CREATE TABLE student_parents (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  student_id UUID NOT NULL REFERENCES students(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  parent_id UUID NOT NULL REFERENCES parents(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  relation VARCHAR(16) NOT NULL
    CHECK (relation IN ('FATHER', 'MOTHER', 'GUARDIAN')),
  is_primary BOOLEAN NOT NULL DEFAULT false,
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX student_parents_pair_active_key
  ON student_parents (student_id, parent_id)
  WHERE deleted_at IS NULL;

CREATE INDEX student_parents_student_id_idx
  ON student_parents (student_id);

CREATE INDEX student_parents_parent_id_idx
  ON student_parents (parent_id);

CREATE TABLE student_enrollments (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  student_id UUID NOT NULL REFERENCES students(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  classroom_id UUID NOT NULL,
  semester_id UUID NOT NULL,
  status VARCHAR(16) NOT NULL DEFAULT 'ACTIVE'
    CHECK (status IN ('ACTIVE', 'PROMOTED', 'REPEATED', 'TRANSFERRED', 'DROPPED', 'GRADUATED')),
  enrolled_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  ended_at TIMESTAMPTZ NULL,
  note TEXT NULL,
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX student_enrollments_student_semester_active_key
  ON student_enrollments (student_id, semester_id)
  WHERE deleted_at IS NULL;

CREATE INDEX student_enrollments_classroom_id_idx
  ON student_enrollments (classroom_id);

CREATE INDEX student_enrollments_semester_id_idx
  ON student_enrollments (semester_id);

CREATE INDEX student_enrollments_status_idx
  ON student_enrollments (status);

CREATE TABLE student_graduations (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  student_id UUID NOT NULL CONSTRAINT student_graduations_student_id_key UNIQUE
    REFERENCES students(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  academic_year_id UUID NOT NULL,
  graduation_date DATE NULL,
  certificate_no VARCHAR(100) NULL,
  note TEXT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX student_graduations_academic_year_id_idx
  ON student_graduations (academic_year_id);

CREATE TABLE student_graduation_holds (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  student_id UUID NOT NULL REFERENCES students(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  academic_year_id UUID NOT NULL,
  reason TEXT NOT NULL,
  decided_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT student_graduation_holds_student_academic_year_key
    UNIQUE (student_id, academic_year_id)
);

CREATE INDEX student_graduation_holds_academic_year_id_idx
  ON student_graduation_holds (academic_year_id);
