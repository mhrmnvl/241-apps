UPDATE roles SET code = 'EMPLOYEE_ADMIN', updated_at = now()
WHERE code = 'HR_ADMIN'
  AND NOT EXISTS (SELECT 1 FROM roles WHERE code = 'EMPLOYEE_ADMIN');
