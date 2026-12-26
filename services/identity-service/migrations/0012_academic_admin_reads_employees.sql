INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r, permissions p
WHERE r.code = 'ACADEMIC_ADMIN'
  AND p.code = 'employees.read'
ON CONFLICT (role_id, permission_id) DO NOTHING;
