CREATE TABLE academic_settings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    singleton BOOLEAN NOT NULL UNIQUE DEFAULT true CHECK (singleton = true),
    weekly_holidays INTEGER[] NOT NULL DEFAULT ARRAY[0]::INTEGER[],
    default_passing_score INTEGER NOT NULL DEFAULT 75 CHECK (default_passing_score BETWEEN 1 AND 100),
    school_name VARCHAR(150),
    school_address VARCHAR(400),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE academic_years (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(50) NOT NULL,
    start_year INTEGER NOT NULL CHECK (start_year BETWEEN 1900 AND 2999),
    is_active BOOLEAN NOT NULL DEFAULT false,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX academic_years_name_active_key
    ON academic_years (name)
    WHERE deleted_at IS NULL;

CREATE UNIQUE INDEX academic_years_single_active_key
    ON academic_years (is_active)
    WHERE is_active = true AND deleted_at IS NULL;

CREATE TABLE semester_types (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(50) NOT NULL,
    sequence INTEGER NOT NULL DEFAULT 99 CHECK (sequence >= 1),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX semester_types_name_active_key
    ON semester_types (name)
    WHERE deleted_at IS NULL;

CREATE TABLE semesters (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    academic_year_id UUID NOT NULL REFERENCES academic_years(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    type_id UUID NOT NULL REFERENCES semester_types(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    start_date DATE,
    end_date DATE,
    is_active BOOLEAN NOT NULL DEFAULT false,
    deleted_at TIMESTAMPTZ,
    CHECK (start_date IS NULL OR end_date IS NULL OR end_date > start_date)
);

CREATE UNIQUE INDEX semesters_year_type_active_key
    ON semesters (academic_year_id, type_id)
    WHERE deleted_at IS NULL;

CREATE UNIQUE INDEX semesters_single_active_key
    ON semesters (is_active)
    WHERE is_active = true AND deleted_at IS NULL;

CREATE INDEX semesters_is_active_idx ON semesters (is_active);
CREATE INDEX semesters_start_date_end_date_idx ON semesters (start_date, end_date);
CREATE INDEX semesters_academic_year_id_idx ON semesters (academic_year_id);

CREATE TABLE academic_calendar_types (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(50) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX academic_calendar_types_name_active_key
    ON academic_calendar_types (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE grades (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    level INTEGER NOT NULL CHECK (level BETWEEN 1 AND 15),
    name VARCHAR(50) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX grades_level_active_key
    ON grades (level)
    WHERE deleted_at IS NULL;

CREATE UNIQUE INDEX grades_name_active_key
    ON grades (name)
    WHERE deleted_at IS NULL;

CREATE TABLE curricula (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    academic_year_id UUID NOT NULL REFERENCES academic_years(id) ON DELETE CASCADE ON UPDATE CASCADE,
    name VARCHAR(100) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX curricula_year_name_active_key
    ON curricula (academic_year_id, LOWER(name))
    WHERE deleted_at IS NULL;

CREATE INDEX curricula_academic_year_id_idx ON curricula (academic_year_id);

CREATE TABLE grade_academic_years (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    grade_id UUID NOT NULL REFERENCES grades(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    academic_year_id UUID NOT NULL REFERENCES academic_years(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    curriculum_id UUID NOT NULL REFERENCES curricula(id) ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE UNIQUE INDEX grade_academic_years_grade_id_academic_year_id_key
    ON grade_academic_years (grade_id, academic_year_id);

CREATE INDEX grade_academic_years_academic_year_id_idx
    ON grade_academic_years (academic_year_id);

CREATE INDEX grade_academic_years_curriculum_id_idx
    ON grade_academic_years (curriculum_id);

CREATE TABLE classrooms (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    academic_year_id UUID NOT NULL REFERENCES academic_years(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    grade_id UUID NOT NULL REFERENCES grades(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    code VARCHAR(20) NOT NULL,
    name VARCHAR(100),
    capacity INTEGER NOT NULL CHECK (capacity BETWEEN 1 AND 100),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX classrooms_year_code_active_key
    ON classrooms (academic_year_id, code)
    WHERE deleted_at IS NULL;

CREATE INDEX classrooms_academic_year_id_idx ON classrooms (academic_year_id);
CREATE INDEX classrooms_grade_id_idx ON classrooms (grade_id);

CREATE TABLE academic_calendars (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    academic_year_id UUID NOT NULL REFERENCES academic_years(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    semester_id UUID REFERENCES semesters(id) ON DELETE SET NULL ON UPDATE CASCADE,
    title VARCHAR(200) NOT NULL,
    type_id UUID NOT NULL REFERENCES academic_calendar_types(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    start_time TIME(0),
    end_time TIME(0),
    description TEXT,
    deleted_at TIMESTAMPTZ,
    CHECK (end_date >= start_date),
    CHECK (
        (start_time IS NULL AND end_time IS NULL)
        OR (start_time IS NOT NULL AND end_time IS NOT NULL AND end_time > start_time)
    )
);

CREATE INDEX academic_calendars_academic_year_id_idx ON academic_calendars (academic_year_id);
CREATE INDEX academic_calendars_semester_id_idx ON academic_calendars (semester_id);
CREATE INDEX academic_calendars_type_id_idx ON academic_calendars (type_id);
CREATE INDEX academic_calendars_start_date_idx ON academic_calendars (start_date);

CREATE TABLE academic_calendar_classrooms (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    academic_calendar_id UUID NOT NULL REFERENCES academic_calendars(id) ON DELETE CASCADE ON UPDATE CASCADE,
    classroom_id UUID NOT NULL REFERENCES classrooms(id) ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE UNIQUE INDEX academic_calendar_classrooms_calendar_classroom_key
    ON academic_calendar_classrooms (academic_calendar_id, classroom_id);

CREATE INDEX academic_calendar_classrooms_classroom_id_idx
    ON academic_calendar_classrooms (classroom_id);

CREATE TABLE classroom_supervisors (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    classroom_id UUID NOT NULL REFERENCES classrooms(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    employee_id UUID NOT NULL,
    semester_id UUID NOT NULL REFERENCES semesters(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX classroom_supervisors_classroom_semester_active_key
    ON classroom_supervisors (classroom_id, semester_id)
    WHERE deleted_at IS NULL;

CREATE INDEX classroom_supervisors_employee_id_idx ON classroom_supervisors (employee_id);

CREATE TABLE classroom_structures (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    classroom_id UUID NOT NULL REFERENCES classrooms(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    semester_id UUID NOT NULL REFERENCES semesters(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    president_id UUID,
    vice_president_id UUID,
    secretary_id UUID,
    treasurer_id UUID,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX classroom_structures_classroom_semester_active_key
    ON classroom_structures (classroom_id, semester_id)
    WHERE deleted_at IS NULL;

CREATE TABLE subjects (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(20),
    name VARCHAR(100) NOT NULL,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX subjects_code_active_key
    ON subjects (code)
    WHERE deleted_at IS NULL AND code IS NOT NULL AND code <> '';

CREATE UNIQUE INDEX subjects_name_active_key
    ON subjects (name)
    WHERE deleted_at IS NULL;

CREATE TABLE curriculum_subjects (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    curriculum_id UUID NOT NULL REFERENCES curricula(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    subject_id UUID NOT NULL REFERENCES subjects(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    hours_per_week INTEGER NOT NULL DEFAULT 2 CHECK (hours_per_week BETWEEN 1 AND 10),
    passing_score INTEGER NOT NULL DEFAULT 75 CHECK (passing_score BETWEEN 0 AND 100),
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX curriculum_subjects_curriculum_subject_active_key
    ON curriculum_subjects (curriculum_id, subject_id)
    WHERE deleted_at IS NULL;

CREATE INDEX curriculum_subjects_curriculum_id_idx ON curriculum_subjects (curriculum_id);
CREATE INDEX curriculum_subjects_subject_id_idx ON curriculum_subjects (subject_id);

CREATE TABLE grade_subject_layouts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    grade_id UUID NOT NULL REFERENCES grades(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    subject_id UUID NOT NULL REFERENCES subjects(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    parent_label VARCHAR(120),
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0)
);

CREATE UNIQUE INDEX grade_subject_layouts_grade_id_subject_id_key
    ON grade_subject_layouts (grade_id, subject_id);

CREATE TABLE time_slot_types (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(30) NOT NULL,
    name VARCHAR(100) NOT NULL,
    is_lesson BOOLEAN NOT NULL DEFAULT true,
    days VARCHAR(16)[] NOT NULL DEFAULT ARRAY[]::VARCHAR(16)[]
        CHECK (days <@ ARRAY['MONDAY', 'TUESDAY', 'WEDNESDAY', 'THURSDAY', 'FRIDAY', 'SATURDAY']::VARCHAR(16)[]),
    default_duration_minutes INTEGER NOT NULL DEFAULT 40 CHECK (default_duration_minutes BETWEEN 1 AND 600),
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX time_slot_types_code_active_key
    ON time_slot_types (code)
    WHERE deleted_at IS NULL;

CREATE TABLE time_slots (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    start_time TIME(0) NOT NULL,
    end_time TIME(0) NOT NULL,
    "order" INTEGER NOT NULL CHECK ("order" >= 1),
    type_id UUID NOT NULL REFERENCES time_slot_types(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    deleted_at TIMESTAMPTZ,
    CHECK (end_time > start_time)
);

CREATE UNIQUE INDEX time_slots_order_active_key
    ON time_slots ("order")
    WHERE deleted_at IS NULL;

CREATE TABLE teaching_assignments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id UUID NOT NULL,
    classroom_id UUID NOT NULL REFERENCES classrooms(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    subject_id UUID NOT NULL REFERENCES subjects(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    semester_id UUID NOT NULL REFERENCES semesters(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    passing_score INTEGER CHECK (passing_score IS NULL OR (passing_score BETWEEN 0 AND 100)),
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX teaching_assignments_unique_active_key
    ON teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
    WHERE deleted_at IS NULL;

CREATE INDEX teaching_assignments_employee_id_idx ON teaching_assignments (employee_id);
CREATE INDEX teaching_assignments_classroom_id_idx ON teaching_assignments (classroom_id);
CREATE INDEX teaching_assignments_subject_id_idx ON teaching_assignments (subject_id);
CREATE INDEX teaching_assignments_semester_id_idx ON teaching_assignments (semester_id);

CREATE TABLE schedules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    teaching_assignment_id UUID NOT NULL REFERENCES teaching_assignments(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    time_slot_id UUID NOT NULL REFERENCES time_slots(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    day VARCHAR(16) NOT NULL CHECK (day IN ('MONDAY', 'TUESDAY', 'WEDNESDAY', 'THURSDAY', 'FRIDAY', 'SATURDAY')),
    room VARCHAR(50),
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX schedules_assignment_day_slot_active_key
    ON schedules (teaching_assignment_id, day, time_slot_id)
    WHERE deleted_at IS NULL;

CREATE INDEX schedules_teaching_assignment_id_idx ON schedules (teaching_assignment_id);
CREATE INDEX schedules_time_slot_id_idx ON schedules (time_slot_id);

CREATE TABLE extracurriculars (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    description VARCHAR(500),
    supervisor_employee_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX extracurriculars_name_active_key
    ON extracurriculars (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE extracurricular_schedules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    extracurricular_id UUID NOT NULL REFERENCES extracurriculars(id) ON DELETE CASCADE ON UPDATE CASCADE,
    day_of_week INTEGER NOT NULL CHECK (day_of_week BETWEEN 1 AND 7),
    start_time VARCHAR(5) NOT NULL,
    end_time VARCHAR(5) NOT NULL,
    place VARCHAR(100),
    CHECK (end_time > start_time)
);

CREATE INDEX extracurricular_schedules_extracurricular_id_idx
    ON extracurricular_schedules (extracurricular_id);

CREATE TABLE extracurricular_members (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    extracurricular_id UUID NOT NULL REFERENCES extracurriculars(id) ON DELETE CASCADE ON UPDATE CASCADE,
    enrollment_id UUID NOT NULL,
    semester_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX extracurricular_members_extracurricular_id_enrollment_id_key
    ON extracurricular_members (extracurricular_id, enrollment_id);

CREATE INDEX extracurricular_members_semester_id_extracurricular_id_idx
    ON extracurricular_members (semester_id, extracurricular_id);

CREATE TABLE occupations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX occupations_name_active_key
    ON occupations (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE educations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX educations_name_active_key
    ON educations (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE income_ranges (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX income_ranges_name_active_key
    ON income_ranges (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE financing_sources (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX financing_sources_name_active_key
    ON financing_sources (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE disability_types (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX disability_types_name_active_key
    ON disability_types (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE special_needs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX special_needs_name_active_key
    ON special_needs (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE student_residences (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX student_residences_name_active_key
    ON student_residences (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE parent_residences (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX parent_residences_name_active_key
    ON parent_residences (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE transportations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX transportations_name_active_key
    ON transportations (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE travel_distances (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX travel_distances_name_active_key
    ON travel_distances (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE travel_times (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX travel_times_name_active_key
    ON travel_times (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE parent_life_statuses (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX parent_life_statuses_name_active_key
    ON parent_life_statuses (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE domiciles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX domiciles_name_active_key
    ON domiciles (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE scholarship_categories (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX scholarship_categories_name_active_key
    ON scholarship_categories (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE scholarship_provider_types (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX scholarship_provider_types_name_active_key
    ON scholarship_provider_types (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE competition_fields (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX competition_fields_name_active_key
    ON competition_fields (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE competition_levels (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0),
    is_active BOOLEAN NOT NULL DEFAULT true,
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX competition_levels_name_active_key
    ON competition_levels (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TABLE student_achievements (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    enrollment_id UUID NOT NULL,
    semester_id UUID NOT NULL,
    name VARCHAR(150) NOT NULL,
    field_id UUID REFERENCES competition_fields(id) ON DELETE SET NULL ON UPDATE CASCADE,
    level_id UUID REFERENCES competition_levels(id) ON DELETE SET NULL ON UPDATE CASCADE,
    rank VARCHAR(50),
    achieved_on DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at TIMESTAMPTZ
);

CREATE INDEX student_achievements_semester_id_enrollment_id_idx
    ON student_achievements (semester_id, enrollment_id);

INSERT INTO academic_settings (singleton, weekly_holidays, default_passing_score)
VALUES (true, ARRAY[0]::INTEGER[], 75)
ON CONFLICT (singleton) DO NOTHING;

INSERT INTO income_ranges (id, name, sort_order) VALUES
    ('ad78a84c-a83f-4888-bdc6-7a9bf2f408d9', 'Kurang dari Rp500.000', 1),
    ('ffc9086f-7df5-40ff-8045-95d194c50e5b', 'Rp500.000–Rp1.000.000', 2),
    ('861993f5-7504-46e8-b888-359c65a4fc6f', 'Rp1.000.000–Rp2.000.000', 3),
    ('3f2b33e9-269f-4302-9b19-896f634512ce', 'Rp2.000.000–Rp3.000.000', 4),
    ('53f22a40-5c05-41a3-a083-0ccf4bd4a194', 'Lebih dari Rp3.000.000', 5)
ON CONFLICT DO NOTHING;

INSERT INTO financing_sources (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Orang tua', 1),
    (gen_random_uuid(), 'Wali', 2),
    (gen_random_uuid(), 'Diri sendiri', 3),
    (gen_random_uuid(), 'Beasiswa', 4),
    (gen_random_uuid(), 'Lainnya', 5)
ON CONFLICT DO NOTHING;

INSERT INTO disability_types (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Tidak ada', 1),
    (gen_random_uuid(), 'Tunanetra', 2),
    (gen_random_uuid(), 'Tunarungu', 3),
    (gen_random_uuid(), 'Tunawicara', 4),
    (gen_random_uuid(), 'Tunadaksa', 5),
    (gen_random_uuid(), 'Tunagrahita', 6),
    (gen_random_uuid(), 'Tunalaras', 7),
    (gen_random_uuid(), 'Autis', 8),
    (gen_random_uuid(), 'Lainnya', 9)
ON CONFLICT DO NOTHING;

INSERT INTO special_needs (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Tidak ada', 1),
    (gen_random_uuid(), 'Lamban belajar', 2),
    (gen_random_uuid(), 'Kesulitan belajar spesifik', 3),
    (gen_random_uuid(), 'Cerdas istimewa/bakat istimewa', 4),
    (gen_random_uuid(), 'Lainnya', 5)
ON CONFLICT DO NOTHING;

INSERT INTO student_residences (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Bersama orang tua', 1),
    (gen_random_uuid(), 'Bersama wali', 2),
    (gen_random_uuid(), 'Kos', 3),
    (gen_random_uuid(), 'Asrama', 4),
    (gen_random_uuid(), 'Pesantren', 5),
    (gen_random_uuid(), 'Panti asuhan', 6),
    (gen_random_uuid(), 'Lainnya', 7)
ON CONFLICT DO NOTHING;

INSERT INTO parent_residences (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Milik sendiri', 1),
    (gen_random_uuid(), 'Rumah orang tua', 2),
    (gen_random_uuid(), 'Sewa/kontrak', 3),
    (gen_random_uuid(), 'Rumah dinas', 4),
    (gen_random_uuid(), 'Menumpang', 5),
    (gen_random_uuid(), 'Lainnya', 6)
ON CONFLICT DO NOTHING;

INSERT INTO transportations (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Jalan kaki', 1),
    (gen_random_uuid(), 'Sepeda', 2),
    (gen_random_uuid(), 'Sepeda motor', 3),
    (gen_random_uuid(), 'Mobil pribadi', 4),
    (gen_random_uuid(), 'Antar jemput sekolah', 5),
    (gen_random_uuid(), 'Angkutan umum', 6),
    (gen_random_uuid(), 'Ojek', 7),
    (gen_random_uuid(), 'Lainnya', 8)
ON CONFLICT DO NOTHING;

INSERT INTO travel_distances (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Kurang dari 1 km', 1),
    (gen_random_uuid(), '1–3 km', 2),
    (gen_random_uuid(), '3–5 km', 3),
    (gen_random_uuid(), '5–10 km', 4),
    (gen_random_uuid(), 'Lebih dari 10 km', 5)
ON CONFLICT DO NOTHING;

INSERT INTO travel_times (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Kurang dari 15 menit', 1),
    (gen_random_uuid(), '15–30 menit', 2),
    (gen_random_uuid(), '30–60 menit', 3),
    (gen_random_uuid(), '1–2 jam', 4),
    (gen_random_uuid(), 'Lebih dari 2 jam', 5)
ON CONFLICT DO NOTHING;

INSERT INTO parent_life_statuses (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Masih hidup', 1),
    (gen_random_uuid(), 'Meninggal', 2),
    (gen_random_uuid(), 'Tidak diketahui', 3)
ON CONFLICT DO NOTHING;

INSERT INTO domiciles (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Dalam negeri', 1),
    (gen_random_uuid(), 'Luar negeri', 2)
ON CONFLICT DO NOTHING;

INSERT INTO scholarship_categories (id, name, sort_order) VALUES
    (gen_random_uuid(), 'KIP/PIP', 0),
    (gen_random_uuid(), 'Prestasi', 1),
    (gen_random_uuid(), 'Kurang mampu', 2),
    (gen_random_uuid(), 'Yatim/piatu', 3),
    (gen_random_uuid(), 'Lainnya', 4)
ON CONFLICT DO NOTHING;

INSERT INTO scholarship_provider_types (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Pemerintah pusat', 1),
    (gen_random_uuid(), 'Pemerintah daerah', 2),
    (gen_random_uuid(), 'Swasta/perusahaan', 3),
    (gen_random_uuid(), 'Yayasan', 4),
    (gen_random_uuid(), 'Perorangan', 5),
    (gen_random_uuid(), 'Lainnya', 6)
ON CONFLICT DO NOTHING;

INSERT INTO competition_fields (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Akademik', 1),
    (gen_random_uuid(), 'Keagamaan', 2),
    (gen_random_uuid(), 'Seni', 3),
    (gen_random_uuid(), 'Olahraga', 4),
    (gen_random_uuid(), 'Lainnya', 5)
ON CONFLICT DO NOTHING;

INSERT INTO competition_levels (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Madrasah/Sekolah', 1),
    (gen_random_uuid(), 'Kecamatan', 2),
    (gen_random_uuid(), 'Kabupaten/Kota', 3),
    (gen_random_uuid(), 'Provinsi', 4),
    (gen_random_uuid(), 'Nasional', 5),
    (gen_random_uuid(), 'Internasional', 6)
ON CONFLICT DO NOTHING;

INSERT INTO occupations (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Tidak bekerja', 1),
    (gen_random_uuid(), 'Ibu rumah tangga', 2),
    (gen_random_uuid(), 'PNS', 3),
    (gen_random_uuid(), 'PPPK', 4),
    (gen_random_uuid(), 'TNI/Polri', 5),
    (gen_random_uuid(), 'Guru/Dosen', 6),
    (gen_random_uuid(), 'Karyawan swasta', 7),
    (gen_random_uuid(), 'Wiraswasta', 8),
    (gen_random_uuid(), 'Pedagang', 9),
    (gen_random_uuid(), 'Petani', 10),
    (gen_random_uuid(), 'Nelayan', 11),
    (gen_random_uuid(), 'Buruh', 12),
    (gen_random_uuid(), 'Lainnya', 13)
ON CONFLICT DO NOTHING;

INSERT INTO educations (id, name, sort_order) VALUES
    (gen_random_uuid(), 'Tidak sekolah', 1),
    (gen_random_uuid(), 'SD/MI', 2),
    (gen_random_uuid(), 'SMP/MTs', 3),
    (gen_random_uuid(), 'SMA/SMK/MA', 4),
    (gen_random_uuid(), 'D1', 5),
    (gen_random_uuid(), 'D2', 6),
    (gen_random_uuid(), 'D3', 7),
    (gen_random_uuid(), 'D4/S1', 8),
    (gen_random_uuid(), 'S2', 9),
    (gen_random_uuid(), 'S3', 10)
ON CONFLICT DO NOTHING;
