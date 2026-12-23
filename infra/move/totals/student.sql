SELECT 'students ' || status::text || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM students GROUP BY 1
UNION ALL
SELECT 'class ' || classroom_id || ', semester ' || semester_id || ', ' || status::text || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*)
FROM student_enrollments GROUP BY 1
ORDER BY 1;
