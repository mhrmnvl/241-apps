INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r, permissions p
WHERE r.code IN ('EXAM_SUPERVISOR', 'EXAM_TECHNICIAN', 'STUDENT_AFFAIRS_STAFF')
  AND p.code = 'semesters.read'
ON CONFLICT (role_id, permission_id) DO NOTHING;
