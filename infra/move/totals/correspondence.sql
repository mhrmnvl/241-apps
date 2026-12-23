SELECT 'outgoing letters ' || status::text || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM outgoing_letters GROUP BY 1
UNION ALL
SELECT 'incoming letters' || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM incoming_letters GROUP BY 1
UNION ALL
SELECT 'dispositions ' || status::text || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM letter_dispositions GROUP BY 1
ORDER BY 1;
