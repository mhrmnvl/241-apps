CREATE TABLE employment_types (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(20) NOT NULL,
  name VARCHAR(100) NOT NULL,
  deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX employment_types_code_active_key
  ON employment_types (LOWER(code))
  WHERE deleted_at IS NULL;

CREATE TABLE position_categories (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(30) NOT NULL,
  name VARCHAR(100) NOT NULL,
  deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX position_categories_code_active_key
  ON position_categories (LOWER(code))
  WHERE deleted_at IS NULL;

CREATE TABLE positions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(100) NOT NULL,
  category_id UUID NOT NULL REFERENCES position_categories(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  is_active BOOLEAN NOT NULL DEFAULT true,
  deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX positions_name_active_key
  ON positions (LOWER(name))
  WHERE deleted_at IS NULL;

CREATE INDEX positions_category_id_idx
  ON positions (category_id);

CREATE TABLE employees (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL UNIQUE,
  nip VARCHAR(20),
  nuptk VARCHAR(20),
  employment_type_id UUID NOT NULL REFERENCES employment_types(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX employees_nip_active_key
  ON employees (nip)
  WHERE deleted_at IS NULL AND nip IS NOT NULL;

CREATE UNIQUE INDEX employees_nuptk_active_key
  ON employees (nuptk)
  WHERE deleted_at IS NULL AND nuptk IS NOT NULL;

CREATE INDEX employees_employment_type_id_idx
  ON employees (employment_type_id);

CREATE TABLE employee_positions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  employee_id UUID NOT NULL REFERENCES employees(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  position_id UUID NOT NULL REFERENCES positions(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  hire_date DATE NOT NULL,
  is_primary BOOLEAN NOT NULL DEFAULT false,
  deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX employee_positions_active_pair_key
  ON employee_positions (employee_id, position_id)
  WHERE deleted_at IS NULL;

CREATE UNIQUE INDEX employee_positions_single_primary_key
  ON employee_positions (employee_id)
  WHERE deleted_at IS NULL AND is_primary = true;

CREATE INDEX employee_positions_employee_id_idx
  ON employee_positions (employee_id);

CREATE INDEX employee_positions_position_id_idx
  ON employee_positions (position_id);

CREATE TABLE salary_components (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(30) NOT NULL,
  name VARCHAR(100) NOT NULL,
  type VARCHAR(24) NOT NULL CHECK (type IN ('BASE', 'ALLOWANCE', 'ATTENDANCE_DRIVEN', 'DEDUCTION')),
  driver VARCHAR(24) CHECK (driver IS NULL OR driver IN ('PRESENT_DAYS', 'ABSENT_DAYS', 'LATE_COUNT', 'LATE_MINUTES', 'EARLY_LEAVE_COUNT', 'LEAVE_DAYS', 'OFFICIAL_DUTY_DAYS')),
  is_active BOOLEAN NOT NULL DEFAULT true,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CHECK (
    (type = 'ATTENDANCE_DRIVEN' AND driver IS NOT NULL)
    OR (type = 'DEDUCTION')
    OR (type IN ('BASE', 'ALLOWANCE') AND driver IS NULL)
  )
);

CREATE UNIQUE INDEX salary_components_code_active_key
  ON salary_components (code)
  WHERE deleted_at IS NULL;

CREATE TABLE salary_assignments (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL,
  component_id UUID NOT NULL REFERENCES salary_components(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  amount BIGINT CHECK (amount IS NULL OR amount >= 0),
  rate BIGINT CHECK (rate IS NULL OR rate >= 0),
  effective_from DATE NOT NULL,
  effective_to DATE CHECK (effective_to IS NULL OR effective_to >= effective_from),
  created_by UUID NOT NULL,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CHECK (
    (amount IS NOT NULL AND rate IS NULL)
    OR (amount IS NULL AND rate IS NOT NULL)
  )
);

CREATE INDEX salary_assignments_user_effective_idx
  ON salary_assignments (user_id, effective_from DESC);

CREATE INDEX salary_assignments_component_id_idx
  ON salary_assignments (component_id);

CREATE TABLE payroll_runs (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  year INTEGER NOT NULL CHECK (year BETWEEN 2000 AND 2100),
  month INTEGER NOT NULL CHECK (month BETWEEN 1 AND 12),
  kind VARCHAR(16) NOT NULL DEFAULT 'ORIGINAL' CHECK (kind IN ('ORIGINAL', 'ADJUSTMENT')),
  sequence INTEGER NOT NULL DEFAULT 1 CHECK (sequence >= 1),
  status VARCHAR(16) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'SUBMITTED', 'APPROVED')),
  rounding_rule VARCHAR(20) NOT NULL DEFAULT 'HALF_UP_RUPIAH',
  created_by UUID NOT NULL,
  submitted_by UUID,
  submitted_at TIMESTAMPTZ,
  approved_by UUID,
  approved_at TIMESTAMPTZ,
  note TEXT,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX payroll_runs_period_key
  ON payroll_runs (year, month, kind, sequence);

CREATE UNIQUE INDEX payroll_runs_original_active_key
  ON payroll_runs (year, month)
  WHERE deleted_at IS NULL AND kind = 'ORIGINAL';

CREATE INDEX payroll_runs_year_month_idx
  ON payroll_runs (year, month);

CREATE TABLE payslips (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  payroll_run_id UUID NOT NULL REFERENCES payroll_runs(id) ON DELETE CASCADE ON UPDATE CASCADE,
  user_id UUID NOT NULL,
  gross_amount BIGINT NOT NULL CHECK (gross_amount >= 0),
  deduction_amount BIGINT NOT NULL CHECK (deduction_amount >= 0),
  net_amount BIGINT NOT NULL,
  present_days INTEGER NOT NULL DEFAULT 0 CHECK (present_days >= 0),
  absent_days INTEGER NOT NULL DEFAULT 0 CHECK (absent_days >= 0),
  late_count INTEGER NOT NULL DEFAULT 0 CHECK (late_count >= 0),
  late_minutes INTEGER NOT NULL DEFAULT 0 CHECK (late_minutes >= 0),
  early_leave_count INTEGER NOT NULL DEFAULT 0 CHECK (early_leave_count >= 0),
  leave_days INTEGER NOT NULL DEFAULT 0 CHECK (leave_days >= 0),
  official_duty_days INTEGER NOT NULL DEFAULT 0 CHECK (official_duty_days >= 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX payslips_payroll_run_id_user_id_key
  ON payslips (payroll_run_id, user_id);

CREATE INDEX payslips_user_id_idx
  ON payslips (user_id);

CREATE TABLE payslip_lines (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  payslip_id UUID NOT NULL REFERENCES payslips(id) ON DELETE CASCADE ON UPDATE CASCADE,
  component_id UUID REFERENCES salary_components(id) ON DELETE SET NULL ON UPDATE CASCADE,
  component_code VARCHAR(30) NOT NULL,
  component_name VARCHAR(100) NOT NULL,
  component_type VARCHAR(24) NOT NULL CHECK (component_type IN ('BASE', 'ALLOWANCE', 'ATTENDANCE_DRIVEN', 'DEDUCTION')),
  amount BIGINT NOT NULL CHECK (amount >= 0),
  driver VARCHAR(24) CHECK (driver IS NULL OR driver IN ('PRESENT_DAYS', 'ABSENT_DAYS', 'LATE_COUNT', 'LATE_MINUTES', 'EARLY_LEAVE_COUNT', 'LEAVE_DAYS', 'OFFICIAL_DUTY_DAYS')),
  driver_count INTEGER CHECK (driver_count IS NULL OR driver_count >= 0),
  rate BIGINT CHECK (rate IS NULL OR rate >= 0)
);

CREATE INDEX payslip_lines_payslip_id_idx
  ON payslip_lines (payslip_id);

INSERT INTO employment_types (code, name)
SELECT v.code, v.name
FROM (VALUES
  ('PNS', 'PNS'),
  ('PPPK', 'PPPK'),
  ('GTY', 'Guru Tetap Yayasan'),
  ('GTT', 'Guru Tidak Tetap'),
  ('PTY', 'Pegawai Tetap Yayasan'),
  ('PTT', 'Pegawai Tidak Tetap')
) AS v(code, name)
WHERE NOT EXISTS (
  SELECT 1
  FROM employment_types e
  WHERE LOWER(e.code) = LOWER(v.code) AND e.deleted_at IS NULL
);

INSERT INTO position_categories (code, name)
SELECT v.code, v.name
FROM (VALUES
  ('LEADERSHIP', 'Pimpinan'),
  ('EDUCATOR', 'Pendidik'),
  ('EDUCATION_STAFF', 'Tenaga Kependidikan')
) AS v(code, name)
WHERE NOT EXISTS (
  SELECT 1
  FROM position_categories c
  WHERE LOWER(c.code) = LOWER(v.code) AND c.deleted_at IS NULL
);

INSERT INTO positions (name, category_id, is_active)
SELECT v.name, c.id, true
FROM (VALUES
  ('Kepala Madrasah', 'LEADERSHIP'),
  ('Wakamad Kurikulum', 'LEADERSHIP'),
  ('Wakamad Kesantrian', 'LEADERSHIP'),
  ('Guru', 'EDUCATOR'),
  ('Kepala TU', 'EDUCATION_STAFF'),
  ('Bendahara', 'EDUCATION_STAFF'),
  ('Operator', 'EDUCATION_STAFF'),
  ('TU Administrasi', 'EDUCATION_STAFF'),
  ('TU Kesantrian', 'EDUCATION_STAFF'),
  ('TU Keuangan', 'EDUCATION_STAFF'),
  ('Humas', 'EDUCATION_STAFF'),
  ('Pustakawan', 'EDUCATION_STAFF'),
  ('Laboran', 'EDUCATION_STAFF'),
  ('Satpam', 'EDUCATION_STAFF'),
  ('Petugas Kebersihan', 'EDUCATION_STAFF')
) AS v(name, category_code)
JOIN position_categories c
  ON LOWER(c.code) = LOWER(v.category_code) AND c.deleted_at IS NULL
WHERE NOT EXISTS (
  SELECT 1
  FROM positions p
  WHERE LOWER(p.name) = LOWER(v.name) AND p.deleted_at IS NULL
);
