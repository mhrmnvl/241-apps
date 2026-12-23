SELECT 'employees' || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*)::text FROM employees GROUP BY 1
UNION ALL
SELECT 'payslips of run ' || payroll_run_id || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*)::text FROM payslips GROUP BY 1
UNION ALL
SELECT 'payslips of run ' || payroll_run_id || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END || ', net', sum(net_amount)::numeric(20,2)::text FROM payslips GROUP BY 1
ORDER BY 1;
