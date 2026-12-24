UPDATE public.academic_calendar_types SET is_holiday = true
WHERE deleted_at IS NULL
  AND lower(name) IN ('hari libur nasional', 'hari libur mingguan', 'hari libur sekolah');
