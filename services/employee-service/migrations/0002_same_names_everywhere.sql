ALTER TABLE payroll_runs RENAME COLUMN created_by TO created_by_id;
ALTER TABLE payroll_runs RENAME COLUMN submitted_by TO submitted_by_id;
ALTER TABLE payroll_runs RENAME COLUMN approved_by TO approved_by_id;
ALTER TABLE salary_assignments RENAME COLUMN created_by TO created_by_id;
