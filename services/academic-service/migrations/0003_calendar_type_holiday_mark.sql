ALTER TABLE academic_calendar_types ADD COLUMN is_holiday BOOLEAN NOT NULL DEFAULT false;

UPDATE academic_calendar_types
SET is_holiday = true
WHERE deleted_at IS NULL
  AND LOWER(name) IN ('hari libur nasional', 'hari libur mingguan', 'hari libur sekolah');
