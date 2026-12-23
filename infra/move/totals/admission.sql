SELECT 'wave ' || wave_id || ', ' || status::text || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*)::text FROM admission_applications GROUP BY 1
UNION ALL
SELECT 'payments ' || status::text, count(*)::text FROM admission_payments GROUP BY 1
UNION ALL
SELECT 'payments ' || status::text || ', total', sum(amount)::numeric(20,2)::text FROM admission_payments GROUP BY 1
ORDER BY 1;
