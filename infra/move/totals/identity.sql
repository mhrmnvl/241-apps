SELECT 'users, ' || CASE WHEN is_active THEN 'active' ELSE 'not active' END || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*) FROM users GROUP BY 1
UNION ALL
SELECT 'role ' || r.code, count(*) FROM user_roles u JOIN roles r ON r.id = u.role_id GROUP BY 1
ORDER BY 1;
