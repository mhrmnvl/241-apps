SELECT 'journal, debit', coalesce(sum(debit), 0)::numeric(20,2)::text FROM journal_lines
UNION ALL
SELECT 'journal, credit', coalesce(sum(credit), 0)::numeric(20,2)::text FROM journal_lines
UNION ALL
SELECT 'bills ' || status::text, count(*)::text FROM student_bills GROUP BY 1
UNION ALL
SELECT 'bills ' || status::text || ', total', sum(total_amount)::numeric(20,2)::text FROM student_bills GROUP BY 1
UNION ALL
SELECT 'bills ' || status::text || ', paid', sum(paid_amount)::numeric(20,2)::text FROM student_bills GROUP BY 1
UNION ALL
SELECT 'payments ' || status::text, count(*)::text FROM student_payments GROUP BY 1
UNION ALL
SELECT 'payments ' || status::text || ', total', sum(total_amount)::numeric(20,2)::text FROM student_payments GROUP BY 1
UNION ALL
SELECT 'cash ' || direction::text || ' ' || status::text, count(*)::text FROM cash_transactions GROUP BY 1
UNION ALL
SELECT 'cash ' || direction::text || ' ' || status::text || ', total', sum(amount)::numeric(20,2)::text FROM cash_transactions GROUP BY 1
UNION ALL
SELECT 'savings accounts', count(*)::text FROM student_savings_accounts
ORDER BY 1;
