WITH generated AS (
  SELECT 'rounded' AS kind, 'planned_amount is a whole number' AS query, 'budget_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "budget_lines" WHERE "planned_amount" <> trunc("planned_amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (planned_amount > 0)' AS query, 'budget_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "budget_lines" WHERE ((planned_amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (end_date > start_date)' AS query, 'budget_plans' AS "table", row_id FROM (SELECT id::text AS row_id FROM "budget_plans" WHERE ((end_date > start_date)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (version >= 1)' AS query, 'budget_plans' AS "table", row_id FROM (SELECT id::text AS row_id FROM "budget_plans" WHERE ((version >= 1)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'cash_transactions' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cash_transactions" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount > 0)' AS query, 'cash_transactions' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cash_transactions" WHERE ((amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'cash_transfers' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cash_transfers" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount > 0)' AS query, 'cash_transfers' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cash_transfers" WHERE ((amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (from_cash_account_id <> to_cash_account_id)' AS query, 'cash_transfers' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cash_transfers" WHERE ((from_cash_account_id <> to_cash_account_id)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'cashier_deposit_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cashier_deposit_items" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount > 0)' AS query, 'cashier_deposit_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cashier_deposit_items" WHERE ((amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'total_amount is a whole number' AS query, 'cashier_deposits' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cashier_deposits" WHERE "total_amount" <> trunc("total_amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (total_amount > 0)' AS query, 'cashier_deposits' AS "table", row_id FROM (SELECT id::text AS row_id FROM "cashier_deposits" WHERE ((total_amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'fee_package_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "fee_package_items" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount > 0)' AS query, 'fee_package_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "fee_package_items" WHERE ((amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (max_installment_semesters >= 1)' AS query, 'fee_packages' AS "table", row_id FROM (SELECT id::text AS row_id FROM "fee_packages" WHERE ((max_installment_semesters >= 1)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'default_amount is a whole number' AS query, 'fee_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "fee_types" WHERE "default_amount" <> trunc("default_amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (default_amount >= 0)' AS query, 'fee_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "fee_types" WHERE ((default_amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (size_bytes > 0)' AS query, 'finance_proof_files' AS "table", row_id FROM (SELECT id::text AS row_id FROM "finance_proof_files" WHERE ((size_bytes > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (month >= 1 AND month <= 12)' AS query, 'fiscal_periods' AS "table", row_id FROM (SELECT id::text AS row_id FROM "fiscal_periods" WHERE ((month >= 1 AND month <= 12)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (year >= 2000 AND year <= 2100)' AS query, 'fiscal_periods' AS "table", row_id FROM (SELECT id::text AS row_id FROM "fiscal_periods" WHERE ((year >= 2000 AND year <= 2100)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'fund_transfers' AS "table", row_id FROM (SELECT id::text AS row_id FROM "fund_transfers" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount > 0)' AS query, 'fund_transfers' AS "table", row_id FROM (SELECT id::text AS row_id FROM "fund_transfers" WHERE ((amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (from_fund_id <> to_fund_id)' AS query, 'fund_transfers' AS "table", row_id FROM (SELECT id::text AS row_id FROM "fund_transfers" WHERE ((from_fund_id <> to_fund_id)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'debit is a whole number' AS query, 'journal_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "journal_lines" WHERE "debit" <> trunc("debit")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'credit is a whole number' AS query, 'journal_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "journal_lines" WHERE "credit" <> trunc("credit")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (credit >= 0)' AS query, 'journal_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "journal_lines" WHERE ((credit >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (debit >= 0)' AS query, 'journal_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "journal_lines" WHERE ((debit >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (debit > 0 AND credit = 0 OR credit > 0 AND debit = 0)' AS query, 'journal_lines' AS "table", row_id FROM (SELECT id::text AS row_id FROM "journal_lines" WHERE ((debit > 0 AND credit = 0 OR credit > 0 AND debit = 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'student_bill_adjustments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_adjustments" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount > 0)' AS query, 'student_bill_adjustments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_adjustments" WHERE ((amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'student_bill_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_items" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'waived_amount is a whole number' AS query, 'student_bill_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_items" WHERE "waived_amount" <> trunc("waived_amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'written_off_amount is a whole number' AS query, 'student_bill_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_items" WHERE "written_off_amount" <> trunc("written_off_amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'paid_amount is a whole number' AS query, 'student_bill_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_items" WHERE "paid_amount" <> trunc("paid_amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount >= 0)' AS query, 'student_bill_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_items" WHERE ((amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (paid_amount >= 0)' AS query, 'student_bill_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_items" WHERE ((paid_amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (period_month IS NULL OR period_month >= 1 AND period_month <= 12)' AS query, 'student_bill_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_items" WHERE ((period_month IS NULL OR period_month >= 1 AND period_month <= 12)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (waived_amount >= 0)' AS query, 'student_bill_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_items" WHERE ((waived_amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (written_off_amount >= 0)' AS query, 'student_bill_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bill_items" WHERE ((written_off_amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'total_amount is a whole number' AS query, 'student_bills' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bills" WHERE "total_amount" <> trunc("total_amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'waived_amount is a whole number' AS query, 'student_bills' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bills" WHERE "waived_amount" <> trunc("waived_amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'written_off_amount is a whole number' AS query, 'student_bills' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bills" WHERE "written_off_amount" <> trunc("written_off_amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'paid_amount is a whole number' AS query, 'student_bills' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bills" WHERE "paid_amount" <> trunc("paid_amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (paid_amount >= 0)' AS query, 'student_bills' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bills" WHERE ((paid_amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (period_month IS NULL OR period_month >= 1 AND period_month <= 12)' AS query, 'student_bills' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bills" WHERE ((period_month IS NULL OR period_month >= 1 AND period_month <= 12)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (total_amount >= 0)' AS query, 'student_bills' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bills" WHERE ((total_amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (waived_amount >= 0)' AS query, 'student_bills' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bills" WHERE ((waived_amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (written_off_amount >= 0)' AS query, 'student_bills' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_bills" WHERE ((written_off_amount >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'discount_value is a whole number' AS query, 'student_fee_concessions' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_fee_concessions" WHERE "discount_value" <> trunc("discount_value")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (discount_type = ''PERCENTAGE'' AND discount_value >= 1 AND discount_value <= 100 OR discount_type = ''FIXED_AMOUNT'' AND discount_value > 0)' AS query, 'student_fee_concessions' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_fee_concessions" WHERE ((discount_type::text = 'PERCENTAGE'::text AND discount_value >= 1 AND discount_value <= 100 OR discount_type::text = 'FIXED_AMOUNT'::text AND discount_value > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (effective_to IS NULL OR effective_to >= effective_from)' AS query, 'student_fee_concessions' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_fee_concessions" WHERE ((effective_to IS NULL OR effective_to >= effective_from)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'student_payment_allocations' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_payment_allocations" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount > 0)' AS query, 'student_payment_allocations' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_payment_allocations" WHERE ((amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'total_amount is a whole number' AS query, 'student_payments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_payments" WHERE "total_amount" <> trunc("total_amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (total_amount > 0)' AS query, 'student_payments' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_payments" WHERE ((total_amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'current_balance is a whole number' AS query, 'student_savings_accounts' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_savings_accounts" WHERE "current_balance" <> trunc("current_balance")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (current_balance >= 0)' AS query, 'student_savings_accounts' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_savings_accounts" WHERE ((current_balance >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'student_savings_transactions' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_savings_transactions" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rounded' AS kind, 'balance_after is a whole number' AS query, 'student_savings_transactions' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_savings_transactions" WHERE "balance_after" <> trunc("balance_after")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount > 0)' AS query, 'student_savings_transactions' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_savings_transactions" WHERE ((amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (balance_after >= 0)' AS query, 'student_savings_transactions' AS "table", row_id FROM (SELECT id::text AS row_id FROM "student_savings_transactions" WHERE ((balance_after >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'transfer_confirmation_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "transfer_confirmation_items" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount > 0)' AS query, 'transfer_confirmation_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "transfer_confirmation_items" WHERE ((amount > 0)) IS FALSE) x
  UNION ALL
  SELECT 'rounded' AS kind, 'amount is a whole number' AS query, 'transfer_confirmations' AS "table", row_id FROM (SELECT id::text AS row_id FROM "transfer_confirmations" WHERE "amount" <> trunc("amount")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (amount > 0)' AS query, 'transfer_confirmations' AS "table", row_id FROM (SELECT id::text AS row_id FROM "transfer_confirmations" WHERE ((amount > 0)) IS FALSE) x
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
