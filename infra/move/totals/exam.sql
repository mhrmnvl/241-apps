SELECT 'sessions ' || status::text, count(*)::text FROM exam_sessions GROUP BY 1
UNION ALL
SELECT 'sessions ' || status::text || ', raw score', coalesce(sum(raw_score::numeric), 0)::numeric(20,4)::text FROM exam_sessions GROUP BY 1
UNION ALL
SELECT 'answers', count(*)::text FROM exam_answers
UNION ALL
SELECT 'answers, score', coalesce(sum(score::numeric), 0)::numeric(20,4)::text FROM exam_answers
ORDER BY 1;
