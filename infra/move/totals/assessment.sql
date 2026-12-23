SELECT 'report cards, ' || CASE WHEN is_published THEN 'published' ELSE 'not published' END || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*)::text FROM report_cards GROUP BY 1
UNION ALL
SELECT 'scores' || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*)::text FROM student_scores GROUP BY 1
UNION ALL
SELECT 'scores, sum' || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, coalesce(sum(score::numeric), 0)::numeric(20,4)::text FROM student_scores GROUP BY 1
UNION ALL
SELECT 'score submissions', count(*)::text FROM score_submissions
ORDER BY 1;
