DELETE FROM role_permissions g
USING roles r, permissions p
WHERE r.id = g.role_id
  AND p.id = g.permission_id
  AND r.code IN ('OPERATOR', 'PRINCIPAL')
  AND p.code = 'inventory-approvals.update';
