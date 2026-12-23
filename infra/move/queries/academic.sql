WITH generated AS (
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'academic_calendar_types' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "academic_calendar_types" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (end_date >= start_date)' AS query, 'academic_calendars' AS "table", row_id FROM (SELECT id::text AS row_id FROM "academic_calendars" WHERE ((end_date >= start_date)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (start_time IS NULL AND end_time IS NULL OR start_time IS NOT NULL AND end_time IS NOT NULL AND end_time > start_time)' AS query, 'academic_calendars' AS "table", row_id FROM (SELECT id::text AS row_id FROM "academic_calendars" WHERE ((start_time IS NULL AND end_time IS NULL OR start_time IS NOT NULL AND end_time IS NOT NULL AND end_time > start_time)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'weekly_holidays is NOT NULL' AS query, 'academic_settings' AS "table", row_id FROM (SELECT id::text AS row_id FROM "academic_settings" WHERE "weekly_holidays" IS NULL) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (default_passing_score >= 1 AND default_passing_score <= 100)' AS query, 'academic_settings' AS "table", row_id FROM (SELECT id::text AS row_id FROM "academic_settings" WHERE ((default_passing_score >= 1 AND default_passing_score <= 100)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (singleton = true)' AS query, 'academic_settings' AS "table", row_id FROM (SELECT id::text AS row_id FROM "academic_settings" WHERE ((singleton = true)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (start_year >= 1900 AND start_year <= 2999)' AS query, 'academic_years' AS "table", row_id FROM (SELECT id::text AS row_id FROM "academic_years" WHERE ((start_year >= 1900 AND start_year <= 2999)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (name) where deleted_at IS NULL' AS query, 'academic_years' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY name) AS n FROM "academic_years" WHERE deleted_at IS NULL AND (name) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (is_active) where is_active = true AND deleted_at IS NULL' AS query, 'academic_years' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY is_active) AS n FROM "academic_years" WHERE is_active = true AND deleted_at IS NULL AND (is_active) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (classroom_id, semester_id) where deleted_at IS NULL' AS query, 'classroom_structures' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY classroom_id, semester_id) AS n FROM "classroom_structures" WHERE deleted_at IS NULL AND (classroom_id) IS NOT NULL AND (semester_id) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (classroom_id, semester_id) where deleted_at IS NULL' AS query, 'classroom_supervisors' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY classroom_id, semester_id) AS n FROM "classroom_supervisors" WHERE deleted_at IS NULL AND (classroom_id) IS NOT NULL AND (semester_id) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (capacity >= 1 AND capacity <= 100)' AS query, 'classrooms' AS "table", row_id FROM (SELECT id::text AS row_id FROM "classrooms" WHERE ((capacity >= 1 AND capacity <= 100)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (academic_year_id, code) where deleted_at IS NULL' AS query, 'classrooms' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY academic_year_id, code) AS n FROM "classrooms" WHERE deleted_at IS NULL AND (academic_year_id) IS NOT NULL AND (code) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'competition_fields' AS "table", row_id FROM (SELECT id::text AS row_id FROM "competition_fields" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'competition_fields' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "competition_fields" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'competition_levels' AS "table", row_id FROM (SELECT id::text AS row_id FROM "competition_levels" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'competition_levels' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "competition_levels" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (academic_year_id, lower(name)) where deleted_at IS NULL' AS query, 'curricula' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY academic_year_id, lower(name::text)) AS n FROM "curricula" WHERE deleted_at IS NULL AND (academic_year_id) IS NOT NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (hours_per_week >= 1 AND hours_per_week <= 10)' AS query, 'curriculum_subjects' AS "table", row_id FROM (SELECT id::text AS row_id FROM "curriculum_subjects" WHERE ((hours_per_week >= 1 AND hours_per_week <= 10)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (passing_score >= 0 AND passing_score <= 100)' AS query, 'curriculum_subjects' AS "table", row_id FROM (SELECT id::text AS row_id FROM "curriculum_subjects" WHERE ((passing_score >= 0 AND passing_score <= 100)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'disability_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "disability_types" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'disability_types' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "disability_types" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'domiciles' AS "table", row_id FROM (SELECT id::text AS row_id FROM "domiciles" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'domiciles' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "domiciles" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'educations' AS "table", row_id FROM (SELECT id::text AS row_id FROM "educations" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'educations' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "educations" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (end_time > start_time)' AS query, 'extracurricular_schedules' AS "table", row_id FROM (SELECT id::text AS row_id FROM "extracurricular_schedules" WHERE ((end_time::text > start_time::text)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (day_of_week >= 1 AND day_of_week <= 7)' AS query, 'extracurricular_schedules' AS "table", row_id FROM (SELECT id::text AS row_id FROM "extracurricular_schedules" WHERE ((day_of_week >= 1 AND day_of_week <= 7)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'extracurriculars' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "extracurriculars" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'financing_sources' AS "table", row_id FROM (SELECT id::text AS row_id FROM "financing_sources" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'financing_sources' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "financing_sources" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'grade_id exists in grades' AS query, 'grade_subject_layouts' AS "table", row_id FROM (SELECT id::text AS row_id FROM "grade_subject_layouts" WHERE "grade_id" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "grades" p WHERE p."id" = "grade_subject_layouts"."grade_id")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'grade_subject_layouts' AS "table", row_id FROM (SELECT id::text AS row_id FROM "grade_subject_layouts" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'subject_id exists in subjects' AS query, 'grade_subject_layouts' AS "table", row_id FROM (SELECT id::text AS row_id FROM "grade_subject_layouts" WHERE "subject_id" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "subjects" p WHERE p."id" = "grade_subject_layouts"."subject_id")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (level >= 1 AND level <= 15)' AS query, 'grades' AS "table", row_id FROM (SELECT id::text AS row_id FROM "grades" WHERE ((level >= 1 AND level <= 15)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (level) where deleted_at IS NULL' AS query, 'grades' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY level) AS n FROM "grades" WHERE deleted_at IS NULL AND (level) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (name) where deleted_at IS NULL' AS query, 'grades' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY name) AS n FROM "grades" WHERE deleted_at IS NULL AND (name) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'income_ranges' AS "table", row_id FROM (SELECT id::text AS row_id FROM "income_ranges" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'income_ranges' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "income_ranges" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'occupations' AS "table", row_id FROM (SELECT id::text AS row_id FROM "occupations" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'occupations' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "occupations" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'parent_life_statuses' AS "table", row_id FROM (SELECT id::text AS row_id FROM "parent_life_statuses" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'parent_life_statuses' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "parent_life_statuses" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'parent_residences' AS "table", row_id FROM (SELECT id::text AS row_id FROM "parent_residences" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'parent_residences' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "parent_residences" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'scholarship_categories' AS "table", row_id FROM (SELECT id::text AS row_id FROM "scholarship_categories" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'scholarship_categories' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "scholarship_categories" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'scholarship_provider_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "scholarship_provider_types" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'scholarship_provider_types' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "scholarship_provider_types" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sequence >= 1)' AS query, 'semester_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "semester_types" WHERE ((sequence >= 1)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (name) where deleted_at IS NULL' AS query, 'semester_types' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY name) AS n FROM "semester_types" WHERE deleted_at IS NULL AND (name) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (start_date IS NULL OR end_date IS NULL OR end_date > start_date)' AS query, 'semesters' AS "table", row_id FROM (SELECT id::text AS row_id FROM "semesters" WHERE ((start_date IS NULL OR end_date IS NULL OR end_date > start_date)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (is_active) where is_active = true AND deleted_at IS NULL' AS query, 'semesters' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY is_active) AS n FROM "semesters" WHERE is_active = true AND deleted_at IS NULL AND (is_active) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (academic_year_id, type_id) where deleted_at IS NULL' AS query, 'semesters' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY academic_year_id, type_id) AS n FROM "semesters" WHERE deleted_at IS NULL AND (academic_year_id) IS NOT NULL AND (type_id) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'special_needs' AS "table", row_id FROM (SELECT id::text AS row_id FROM "special_needs" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'special_needs' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "special_needs" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'student_residences' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_residences" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'student_residences' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "student_residences" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (code) where deleted_at IS NULL AND code IS NOT NULL AND code <> ''''' AS query, 'subjects' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY code) AS n FROM "subjects" WHERE deleted_at IS NULL AND code IS NOT NULL AND code::text <> ''::text AND (code) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (passing_score IS NULL OR passing_score >= 0 AND passing_score <= 100)' AS query, 'teaching_assignments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "teaching_assignments" WHERE ((passing_score IS NULL OR passing_score >= 0 AND passing_score <= 100)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'days is NOT NULL' AS query, 'time_slot_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "time_slot_types" WHERE "days" IS NULL) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (default_duration_minutes >= 1 AND default_duration_minutes <= 600)' AS query, 'time_slot_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "time_slot_types" WHERE ((default_duration_minutes >= 1 AND default_duration_minutes <= 600)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (end_time > start_time)' AS query, 'time_slots' AS "table", row_id FROM (SELECT id::text AS row_id FROM "time_slots" WHERE ((end_time > start_time)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (order >= 1)' AS query, 'time_slots' AS "table", row_id FROM (SELECT id::text AS row_id FROM "time_slots" WHERE (("order" >= 1)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (type_id, order) where deleted_at IS NULL' AS query, 'time_slots' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY type_id, "order") AS n FROM "time_slots" WHERE deleted_at IS NULL AND (type_id) IS NOT NULL AND ("order") IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'transportations' AS "table", row_id FROM (SELECT id::text AS row_id FROM "transportations" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'transportations' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "transportations" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'travel_distances' AS "table", row_id FROM (SELECT id::text AS row_id FROM "travel_distances" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'travel_distances' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "travel_distances" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sort_order >= 0)' AS query, 'travel_times' AS "table", row_id FROM (SELECT id::text AS row_id FROM "travel_times" WHERE ((sort_order >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'travel_times' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "travel_times" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
