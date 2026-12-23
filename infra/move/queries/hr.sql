WITH generated AS (
  SELECT 'rejected' AS kind, 'unique (employee_id, position_id) where deleted_at IS NULL' AS query, 'employee_positions' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY employee_id, position_id) AS n FROM "employee_positions" WHERE deleted_at IS NULL AND (employee_id) IS NOT NULL AND (position_id) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (employee_id) where deleted_at IS NULL AND is_primary = true' AS query, 'employee_positions' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY employee_id) AS n FROM "employee_positions" WHERE deleted_at IS NULL AND is_primary = true AND (employee_id) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(code)) where deleted_at IS NULL' AS query, 'employment_types' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(code::text)) AS n FROM "employment_types" WHERE deleted_at IS NULL AND (lower(code::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (month >= 1 AND month <= 12)' AS query, 'payroll_runs' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payroll_runs" WHERE ((month >= 1 AND month <= 12)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sequence >= 1)' AS query, 'payroll_runs' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payroll_runs" WHERE ((sequence >= 1)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (year >= 2000 AND year <= 2100)' AS query, 'payroll_runs' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payroll_runs" WHERE ((year >= 2000 AND year <= 2100)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (year, month) where deleted_at IS NULL AND kind = ''ORIGINAL''' AS query, 'payroll_runs' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY year, month) AS n FROM "payroll_runs" WHERE deleted_at IS NULL AND kind::text = 'ORIGINAL'::text AND (year) IS NOT NULL AND (month) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'payslip_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslip_lines" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'rate is a whole number' AS query, 'payslip_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslip_lines" WHERE "rate" <> trunc("rate")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount >= 0)' AS query, 'payslip_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslip_lines" WHERE ((amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (driver_count IS NULL OR driver_count >= 0)' AS query, 'payslip_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslip_lines" WHERE ((driver_count IS NULL OR driver_count >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (rate IS NULL OR rate >= 0)' AS query, 'payslip_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslip_lines" WHERE ((rate IS NULL OR rate >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'gross_amount is a whole number' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE "gross_amount" <> trunc("gross_amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'deduction_amount is a whole number' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE "deduction_amount" <> trunc("deduction_amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'net_amount is a whole number' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE "net_amount" <> trunc("net_amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (absent_days >= 0)' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE ((absent_days >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (deduction_amount >= 0)' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE ((deduction_amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (early_leave_count >= 0)' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE ((early_leave_count >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (gross_amount >= 0)' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE ((gross_amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (late_count >= 0)' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE ((late_count >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (late_minutes >= 0)' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE ((late_minutes >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (leave_days >= 0)' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE ((leave_days >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (official_duty_days >= 0)' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE ((official_duty_days >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (present_days >= 0)' AS query, 'payslips' AS "table", row_id FROM (SELECT id::text AS row_id FROM "payslips" WHERE ((present_days >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(code)) where deleted_at IS NULL' AS query, 'position_categories' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(code::text)) AS n FROM "position_categories" WHERE deleted_at IS NULL AND (lower(code::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (lower(name)) where deleted_at IS NULL' AS query, 'positions' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY lower(name::text)) AS n FROM "positions" WHERE deleted_at IS NULL AND (lower(name::text)) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'salary_assignments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "salary_assignments" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'rate is a whole number' AS query, 'salary_assignments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "salary_assignments" WHERE "rate" <> trunc("rate")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount IS NULL OR amount >= 0)' AS query, 'salary_assignments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "salary_assignments" WHERE ((amount IS NULL OR amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (effective_to IS NULL OR effective_to >= effective_from)' AS query, 'salary_assignments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "salary_assignments" WHERE ((effective_to IS NULL OR effective_to >= effective_from)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount IS NOT NULL AND rate IS NULL OR amount IS NULL AND rate IS NOT NULL)' AS query, 'salary_assignments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "salary_assignments" WHERE ((amount IS NOT NULL AND rate IS NULL OR amount IS NULL AND rate IS NOT NULL)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (rate IS NULL OR rate >= 0)' AS query, 'salary_assignments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "salary_assignments" WHERE ((rate IS NULL OR rate >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (type = ''ATTENDANCE_DRIVEN'' AND driver IS NOT NULL OR type = ''DEDUCTION'' OR (type = ANY (ARRAY[''BASE'', ''ALLOWANCE''])) AND driver IS NULL)' AS query, 'salary_components' AS "table", row_id FROM (SELECT id::text AS row_id FROM "salary_components" WHERE ((type::text = 'ATTENDANCE_DRIVEN'::text AND driver IS NOT NULL OR type::text = 'DEDUCTION'::text OR (type::text = ANY (ARRAY['BASE'::character varying, 'ALLOWANCE'::character varying]::text[])) AND driver IS NULL)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (code) where deleted_at IS NULL' AS query, 'salary_components' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY code) AS n FROM "salary_components" WHERE deleted_at IS NULL AND (code) IS NOT NULL) x WHERE n > 1
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
