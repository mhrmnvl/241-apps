SELECT 'posts ' || status::text || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM portal_posts GROUP BY 1
UNION ALL
SELECT 'pages ' || status::text, count(*) FROM portal_pages GROUP BY 1
ORDER BY 1;
