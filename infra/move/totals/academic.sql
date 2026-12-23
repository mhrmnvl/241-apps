SELECT 'classes of year ' || academic_year_id || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM classrooms GROUP BY 1
UNION ALL
SELECT 'schedules' || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM schedules GROUP BY 1
UNION ALL
SELECT 'teaching assignments' || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM teaching_assignments GROUP BY 1
ORDER BY 1;
