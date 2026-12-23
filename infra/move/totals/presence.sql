SELECT 'scans ' || outcome::text, count(*) FROM presence_scans GROUP BY 1
UNION ALL
SELECT 'daily presences ' || coalesce(status::text, 'open') || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM daily_presences GROUP BY 1
UNION ALL
SELECT 'leave requests ' || status::text || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM leave_requests GROUP BY 1
ORDER BY 1;
