CREATE TABLE accounts (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(20) NOT NULL UNIQUE,
  name VARCHAR(150) NOT NULL,
  type VARCHAR(20) NOT NULL CHECK (type IN ('ASSET', 'LIABILITY', 'NET_ASSET', 'REVENUE', 'EXPENSE')),
  normal_balance VARCHAR(10) NOT NULL CHECK (normal_balance IN ('DEBIT', 'CREDIT')),
  restriction VARCHAR(20) CHECK (restriction IS NULL OR restriction IN ('UNRESTRICTED', 'RESTRICTED')),
  parent_id UUID REFERENCES accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  is_posting BOOLEAN NOT NULL DEFAULT true,
  is_system BOOLEAN NOT NULL DEFAULT false,
  is_active BOOLEAN NOT NULL DEFAULT true,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX accounts_parent_id_idx ON accounts (parent_id);
CREATE INDEX accounts_type_is_active_idx ON accounts (type, is_active);

CREATE TABLE cash_accounts (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(30) NOT NULL UNIQUE,
  name VARCHAR(150) NOT NULL,
  type VARCHAR(10) NOT NULL CHECK (type IN ('CASH', 'BANK')),
  bank_name VARCHAR(100),
  account_number VARCHAR(50),
  account_holder VARCHAR(150),
  coa_account_id UUID NOT NULL UNIQUE REFERENCES accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  is_default BOOLEAN NOT NULL DEFAULT false,
  is_active BOOLEAN NOT NULL DEFAULT true,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE funds (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(30) NOT NULL UNIQUE,
  name VARCHAR(150) NOT NULL,
  restriction VARCHAR(20) NOT NULL CHECK (restriction IN ('UNRESTRICTED', 'RESTRICTED')),
  kind VARCHAR(20) NOT NULL DEFAULT 'OPERATIONAL' CHECK (kind IN ('OPERATIONAL', 'SAVINGS')),
  description TEXT,
  is_system BOOLEAN NOT NULL DEFAULT false,
  is_active BOOLEAN NOT NULL DEFAULT true,
  sort_order INT NOT NULL DEFAULT 0,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE transaction_categories (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  fund_id UUID NOT NULL REFERENCES funds(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  code VARCHAR(50) NOT NULL,
  name VARCHAR(150) NOT NULL,
  direction VARCHAR(10) NOT NULL CHECK (direction IN ('INFLOW', 'OUTFLOW')),
  scope VARCHAR(20) NOT NULL DEFAULT 'GENERAL' CHECK (scope IN ('INTERNAL', 'EXTERNAL', 'GENERAL')),
  coa_account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  is_active BOOLEAN NOT NULL DEFAULT true,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (fund_id, code)
);

CREATE INDEX transaction_categories_fund_dir_active_idx ON transaction_categories (fund_id, direction, is_active);
CREATE INDEX transaction_categories_coa_account_id_idx ON transaction_categories (coa_account_id);

CREATE TABLE fiscal_periods (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  year INT NOT NULL CHECK (year BETWEEN 2000 AND 2100),
  month INT NOT NULL CHECK (month BETWEEN 1 AND 12),
  status VARCHAR(10) NOT NULL DEFAULT 'OPEN' CHECK (status IN ('OPEN', 'CLOSED')),
  closed_by UUID,
  closed_at TIMESTAMPTZ,
  reopen_reason TEXT,
  reopened_by UUID,
  reopened_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (year, month)
);

CREATE TABLE document_sequences (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  prefix VARCHAR(16) NOT NULL,
  period_key VARCHAR(16) NOT NULL,
  last_value INT NOT NULL DEFAULT 0,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (prefix, period_key)
);

CREATE TABLE journal_entries (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  entry_number VARCHAR(30) NOT NULL UNIQUE,
  entry_date DATE NOT NULL,
  description TEXT NOT NULL,
  source_type VARCHAR(30) NOT NULL CHECK (source_type IN (
    'OPENING_BALANCE', 'CASH_INFLOW', 'CASH_OUTFLOW', 'CASH_TRANSFER',
    'FUND_TRANSFER', 'BILL_ISSUE', 'BILL_PAYMENT', 'BILL_WAIVER',
    'BILL_WRITEOFF', 'SAVINGS_DEPOSIT', 'SAVINGS_WITHDRAWAL',
    'ADMISSION_IMPORT', 'PAYROLL_IMPORT', 'MANUAL_ADJUSTMENT', 'REVERSAL'
  )),
  source_id UUID,
  source_ref VARCHAR(150),
  status VARCHAR(15) NOT NULL DEFAULT 'POSTED' CHECK (status IN ('POSTED', 'REVERSED')),
  reverses_entry_id UUID UNIQUE REFERENCES journal_entries(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  reversed_by_entry_id UUID UNIQUE REFERENCES journal_entries(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  created_by UUID NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX journal_entries_source_ref_posted_key
  ON journal_entries (source_ref)
  WHERE source_ref IS NOT NULL AND status = 'POSTED';
CREATE INDEX journal_entries_entry_date_idx ON journal_entries (entry_date);
CREATE INDEX journal_entries_source_type_source_id_idx ON journal_entries (source_type, source_id);

CREATE TABLE journal_lines (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  journal_entry_id UUID NOT NULL REFERENCES journal_entries(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  line_order INT NOT NULL,
  account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  fund_id UUID REFERENCES funds(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  category_id UUID REFERENCES transaction_categories(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  debit BIGINT NOT NULL CHECK (debit >= 0),
  credit BIGINT NOT NULL CHECK (credit >= 0),
  memo TEXT,
  CONSTRAINT journal_lines_debit_or_credit_chk CHECK ((debit > 0 AND credit = 0) OR (credit > 0 AND debit = 0)),
  UNIQUE (journal_entry_id, line_order)
);

CREATE INDEX journal_lines_account_id_idx ON journal_lines (account_id);
CREATE INDEX journal_lines_fund_id_idx ON journal_lines (fund_id);
CREATE INDEX journal_lines_category_id_idx ON journal_lines (category_id);

CREATE TABLE finance_proof_files (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  original_name VARCHAR(255) NOT NULL,
  mime_type VARCHAR(100) NOT NULL,
  size_bytes INT NOT NULL CHECK (size_bytes > 0),
  storage_key VARCHAR(255) NOT NULL UNIQUE,
  uploaded_by UUID NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE cash_transactions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  document_number VARCHAR(30) NOT NULL UNIQUE,
  direction VARCHAR(10) NOT NULL CHECK (direction IN ('INFLOW', 'OUTFLOW')),
  transaction_date DATE NOT NULL,
  cash_account_id UUID NOT NULL REFERENCES cash_accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  fund_id UUID NOT NULL REFERENCES funds(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  category_id UUID NOT NULL REFERENCES transaction_categories(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  amount BIGINT NOT NULL CHECK (amount > 0),
  description TEXT NOT NULL,
  counterparty VARCHAR(150),
  proof_file_id UUID REFERENCES finance_proof_files(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  status VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'PENDING_APPROVAL', 'APPROVED', 'REJECTED', 'VOIDED')),
  budget_warning_confirmed BOOLEAN NOT NULL DEFAULT false,
  created_by UUID NOT NULL,
  submitted_at TIMESTAMPTZ,
  approved_by UUID,
  approved_at TIMESTAMPTZ,
  rejection_reason TEXT,
  void_reason TEXT,
  journal_entry_id UUID REFERENCES journal_entries(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX cash_transactions_transaction_date_idx ON cash_transactions (transaction_date);
CREATE INDEX cash_transactions_status_transaction_date_idx ON cash_transactions (status, transaction_date);
CREATE INDEX cash_transactions_cash_account_id_idx ON cash_transactions (cash_account_id);
CREATE INDEX cash_transactions_fund_id_idx ON cash_transactions (fund_id);
CREATE INDEX cash_transactions_category_id_idx ON cash_transactions (category_id);
CREATE INDEX cash_transactions_journal_entry_id_idx ON cash_transactions (journal_entry_id);

CREATE TABLE cash_transfers (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  document_number VARCHAR(30) NOT NULL UNIQUE,
  transfer_date DATE NOT NULL,
  from_cash_account_id UUID NOT NULL REFERENCES cash_accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  to_cash_account_id UUID NOT NULL REFERENCES cash_accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  fund_id UUID NOT NULL REFERENCES funds(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  amount BIGINT NOT NULL CHECK (amount > 0),
  description TEXT NOT NULL,
  status VARCHAR(10) NOT NULL DEFAULT 'POSTED' CHECK (status IN ('POSTED', 'VOIDED')),
  created_by UUID NOT NULL,
  void_reason TEXT,
  journal_entry_id UUID REFERENCES journal_entries(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  CONSTRAINT cash_transfers_distinct_accounts_chk CHECK (from_cash_account_id <> to_cash_account_id)
);

CREATE INDEX cash_transfers_transfer_date_idx ON cash_transfers (transfer_date);
CREATE INDEX cash_transfers_from_cash_account_id_idx ON cash_transfers (from_cash_account_id);
CREATE INDEX cash_transfers_to_cash_account_id_idx ON cash_transfers (to_cash_account_id);
CREATE INDEX cash_transfers_fund_id_idx ON cash_transfers (fund_id);
CREATE INDEX cash_transfers_journal_entry_id_idx ON cash_transfers (journal_entry_id);

CREATE TABLE fund_transfers (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  document_number VARCHAR(30) NOT NULL UNIQUE,
  transfer_date DATE NOT NULL,
  cash_account_id UUID NOT NULL REFERENCES cash_accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  from_fund_id UUID NOT NULL REFERENCES funds(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  to_fund_id UUID NOT NULL REFERENCES funds(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  amount BIGINT NOT NULL CHECK (amount > 0),
  description TEXT NOT NULL,
  status VARCHAR(10) NOT NULL DEFAULT 'POSTED' CHECK (status IN ('POSTED', 'VOIDED')),
  created_by UUID NOT NULL,
  void_reason TEXT,
  journal_entry_id UUID REFERENCES journal_entries(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  CONSTRAINT fund_transfers_distinct_funds_chk CHECK (from_fund_id <> to_fund_id)
);

CREATE INDEX fund_transfers_transfer_date_idx ON fund_transfers (transfer_date);
CREATE INDEX fund_transfers_cash_account_id_idx ON fund_transfers (cash_account_id);
CREATE INDEX fund_transfers_from_fund_id_idx ON fund_transfers (from_fund_id);
CREATE INDEX fund_transfers_to_fund_id_idx ON fund_transfers (to_fund_id);
CREATE INDEX fund_transfers_journal_entry_id_idx ON fund_transfers (journal_entry_id);

CREATE TABLE fee_types (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(50) NOT NULL UNIQUE,
  name VARCHAR(150) NOT NULL,
  fund_id UUID NOT NULL REFERENCES funds(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  category_id UUID NOT NULL REFERENCES transaction_categories(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  receivable_coa_id UUID NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  revenue_coa_id UUID NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  billing_cycle VARCHAR(15) NOT NULL CHECK (billing_cycle IN ('MONTHLY', 'SEMESTER', 'ONE_TIME')),
  default_amount BIGINT NOT NULL CHECK (default_amount >= 0),
  is_active BOOLEAN NOT NULL DEFAULT true,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX fee_types_fund_id_is_active_idx ON fee_types (fund_id, is_active);
CREATE INDEX fee_types_category_id_idx ON fee_types (category_id);
CREATE INDEX fee_types_receivable_coa_id_idx ON fee_types (receivable_coa_id);
CREATE INDEX fee_types_revenue_coa_id_idx ON fee_types (revenue_coa_id);

CREATE TABLE fee_packages (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(50) NOT NULL UNIQUE,
  name VARCHAR(150) NOT NULL,
  description TEXT,
  max_installment_semesters INT NOT NULL DEFAULT 1 CHECK (max_installment_semesters >= 1),
  is_active BOOLEAN NOT NULL DEFAULT true,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE fee_package_items (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  fee_package_id UUID NOT NULL REFERENCES fee_packages(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  fee_type_id UUID NOT NULL REFERENCES fee_types(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  amount BIGINT NOT NULL CHECK (amount > 0),
  sort_order INT NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (fee_package_id, fee_type_id)
);

CREATE INDEX fee_package_items_fee_type_id_idx ON fee_package_items (fee_type_id);

CREATE TABLE student_fee_concessions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL,
  fee_type_id UUID NOT NULL REFERENCES fee_types(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  discount_type VARCHAR(20) NOT NULL CHECK (discount_type IN ('PERCENTAGE', 'FIXED_AMOUNT')),
  discount_value BIGINT NOT NULL,
  effective_from DATE NOT NULL,
  effective_to DATE,
  reason TEXT NOT NULL,
  is_active BOOLEAN NOT NULL DEFAULT true,
  approved_by UUID NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  CONSTRAINT student_fee_concessions_discount_value_chk CHECK (
    (discount_type = 'PERCENTAGE' AND discount_value BETWEEN 1 AND 100)
    OR (discount_type = 'FIXED_AMOUNT' AND discount_value > 0)
  ),
  CONSTRAINT student_fee_concessions_effective_range_chk CHECK (
    effective_to IS NULL OR effective_to >= effective_from
  )
);

CREATE INDEX student_fee_concessions_user_fee_active_idx ON student_fee_concessions (user_id, fee_type_id, is_active);
CREATE INDEX student_fee_concessions_fee_type_id_idx ON student_fee_concessions (fee_type_id);

CREATE TABLE student_bills (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  bill_number VARCHAR(30) NOT NULL UNIQUE,
  payer_user_id UUID NOT NULL,
  payer_kind VARCHAR(15) NOT NULL CHECK (payer_kind IN ('APPLICANT', 'STUDENT')),
  payer_name_snapshot VARCHAR(150) NOT NULL,
  payer_code_snapshot VARCHAR(60) NOT NULL,
  admission_application_id UUID,
  student_id UUID,
  academic_year_id UUID NOT NULL,
  semester_id UUID,
  period_year INT,
  period_month INT CHECK (period_month IS NULL OR period_month BETWEEN 1 AND 12),
  issue_date DATE NOT NULL,
  due_date DATE,
  is_opening_balance BOOLEAN NOT NULL DEFAULT false,
  fee_package_id UUID REFERENCES fee_packages(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  total_amount BIGINT NOT NULL CHECK (total_amount >= 0),
  waived_amount BIGINT NOT NULL DEFAULT 0 CHECK (waived_amount >= 0),
  written_off_amount BIGINT NOT NULL DEFAULT 0 CHECK (written_off_amount >= 0),
  paid_amount BIGINT NOT NULL DEFAULT 0 CHECK (paid_amount >= 0),
  status VARCHAR(15) NOT NULL DEFAULT 'OPEN' CHECK (status IN ('OPEN', 'PARTIAL', 'PAID', 'WAIVED', 'WRITTEN_OFF', 'VOIDED')),
  max_installment_semesters INT,
  note TEXT,
  void_reason TEXT,
  issue_journal_entry_id UUID REFERENCES journal_entries(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  created_by UUID NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX student_bills_payer_user_id_status_idx ON student_bills (payer_user_id, status);
CREATE INDEX student_bills_academic_year_id_status_idx ON student_bills (academic_year_id, status);
CREATE INDEX student_bills_due_date_status_idx ON student_bills (due_date, status);
CREATE INDEX student_bills_issue_date_idx ON student_bills (issue_date);
CREATE INDEX student_bills_fee_package_id_idx ON student_bills (fee_package_id);
CREATE INDEX student_bills_issue_journal_entry_id_idx ON student_bills (issue_journal_entry_id);

CREATE TABLE student_bill_items (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  bill_id UUID NOT NULL REFERENCES student_bills(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  payer_user_id UUID NOT NULL,
  fee_type_id UUID NOT NULL REFERENCES fee_types(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  fund_id UUID NOT NULL REFERENCES funds(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  category_id UUID NOT NULL REFERENCES transaction_categories(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  receivable_coa_id UUID NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  revenue_coa_id UUID NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  description VARCHAR(255) NOT NULL,
  period_year INT,
  period_month INT CHECK (period_month IS NULL OR period_month BETWEEN 1 AND 12),
  amount BIGINT NOT NULL CHECK (amount >= 0),
  waived_amount BIGINT NOT NULL DEFAULT 0 CHECK (waived_amount >= 0),
  written_off_amount BIGINT NOT NULL DEFAULT 0 CHECK (written_off_amount >= 0),
  paid_amount BIGINT NOT NULL DEFAULT 0 CHECK (paid_amount >= 0),
  is_voided BOOLEAN NOT NULL DEFAULT false,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX student_bill_items_monthly_unique
  ON student_bill_items (payer_user_id, fee_type_id, period_year, period_month)
  WHERE period_year IS NOT NULL AND period_month IS NOT NULL AND is_voided = false;
CREATE INDEX student_bill_items_bill_id_idx ON student_bill_items (bill_id);
CREATE INDEX student_bill_items_fee_type_id_idx ON student_bill_items (fee_type_id);
CREATE INDEX student_bill_items_fund_id_idx ON student_bill_items (fund_id);
CREATE INDEX student_bill_items_category_id_idx ON student_bill_items (category_id);
CREATE INDEX student_bill_items_receivable_coa_id_idx ON student_bill_items (receivable_coa_id);
CREATE INDEX student_bill_items_revenue_coa_id_idx ON student_bill_items (revenue_coa_id);
CREATE INDEX student_bill_items_payer_user_id_is_voided_idx ON student_bill_items (payer_user_id, is_voided);

CREATE TABLE student_bill_adjustments (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  bill_id UUID NOT NULL REFERENCES student_bills(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  bill_item_id UUID NOT NULL REFERENCES student_bill_items(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  kind VARCHAR(15) NOT NULL CHECK (kind IN ('WAIVER', 'WRITEOFF')),
  amount BIGINT NOT NULL CHECK (amount > 0),
  reason TEXT NOT NULL,
  approved_by UUID NOT NULL,
  journal_entry_id UUID NOT NULL REFERENCES journal_entries(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX student_bill_adjustments_bill_id_idx ON student_bill_adjustments (bill_id);
CREATE INDEX student_bill_adjustments_bill_item_id_idx ON student_bill_adjustments (bill_item_id);
CREATE INDEX student_bill_adjustments_journal_entry_id_idx ON student_bill_adjustments (journal_entry_id);

CREATE TABLE student_payments (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  receipt_number VARCHAR(30) NOT NULL UNIQUE,
  payment_date DATE NOT NULL,
  payer_user_id UUID NOT NULL,
  cash_account_id UUID NOT NULL REFERENCES cash_accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  payment_method VARCHAR(15) NOT NULL CHECK (payment_method IN ('CASH', 'TRANSFER')),
  total_amount BIGINT NOT NULL CHECK (total_amount > 0),
  proof_file_id UUID REFERENCES finance_proof_files(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  note TEXT,
  status VARCHAR(15) NOT NULL DEFAULT 'POSTED' CHECK (status IN ('POSTED', 'VOIDED')),
  void_reason TEXT,
  received_by UUID NOT NULL,
  journal_entry_id UUID NOT NULL REFERENCES journal_entries(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX student_payments_payment_date_idx ON student_payments (payment_date);
CREATE INDEX student_payments_payer_user_id_status_idx ON student_payments (payer_user_id, status);
CREATE INDEX student_payments_cash_account_id_idx ON student_payments (cash_account_id);
CREATE INDEX student_payments_proof_file_id_idx ON student_payments (proof_file_id);
CREATE INDEX student_payments_journal_entry_id_idx ON student_payments (journal_entry_id);

CREATE TABLE student_payment_allocations (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  payment_id UUID NOT NULL REFERENCES student_payments(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  bill_id UUID NOT NULL REFERENCES student_bills(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  bill_item_id UUID NOT NULL REFERENCES student_bill_items(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  amount BIGINT NOT NULL CHECK (amount > 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (payment_id, bill_item_id)
);

CREATE INDEX student_payment_allocations_bill_id_idx ON student_payment_allocations (bill_id);
CREATE INDEX student_payment_allocations_bill_item_id_idx ON student_payment_allocations (bill_item_id);

CREATE TABLE student_savings_accounts (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL UNIQUE,
  current_balance BIGINT NOT NULL DEFAULT 0 CHECK (current_balance >= 0),
  is_active BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE student_savings_transactions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  slip_number VARCHAR(30) NOT NULL UNIQUE,
  savings_account_id UUID NOT NULL REFERENCES student_savings_accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  transaction_date DATE NOT NULL,
  type VARCHAR(20) NOT NULL CHECK (type IN ('DEPOSIT', 'WITHDRAWAL', 'OPENING_BALANCE')),
  cash_account_id UUID NOT NULL REFERENCES cash_accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  amount BIGINT NOT NULL CHECK (amount > 0),
  balance_after BIGINT NOT NULL CHECK (balance_after >= 0),
  note TEXT,
  status VARCHAR(15) NOT NULL DEFAULT 'POSTED' CHECK (status IN ('POSTED', 'VOIDED')),
  void_reason TEXT,
  processed_by UUID NOT NULL,
  journal_entry_id UUID NOT NULL REFERENCES journal_entries(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX student_savings_transactions_account_date_idx ON student_savings_transactions (savings_account_id, transaction_date);
CREATE INDEX student_savings_transactions_transaction_date_idx ON student_savings_transactions (transaction_date);
CREATE INDEX student_savings_transactions_cash_account_id_idx ON student_savings_transactions (cash_account_id);
CREATE INDEX student_savings_transactions_journal_entry_id_idx ON student_savings_transactions (journal_entry_id);

CREATE TABLE budget_plans (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  academic_year_id UUID NOT NULL,
  name VARCHAR(150) NOT NULL,
  start_date DATE NOT NULL,
  end_date DATE NOT NULL,
  version INT NOT NULL DEFAULT 1 CHECK (version >= 1),
  status VARCHAR(15) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'APPROVED', 'SUPERSEDED')),
  approved_by UUID,
  approved_at TIMESTAMPTZ,
  created_by UUID,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  CONSTRAINT budget_plans_date_range_chk CHECK (end_date > start_date),
  UNIQUE (academic_year_id, version)
);

CREATE UNIQUE INDEX budget_plans_approved_academic_year_key
  ON budget_plans (academic_year_id)
  WHERE status = 'APPROVED';
CREATE INDEX budget_plans_academic_year_id_status_idx ON budget_plans (academic_year_id, status);
CREATE INDEX budget_plans_start_date_end_date_idx ON budget_plans (start_date, end_date);

CREATE TABLE budget_lines (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  budget_plan_id UUID NOT NULL REFERENCES budget_plans(id) ON DELETE CASCADE ON UPDATE CASCADE,
  fund_id UUID NOT NULL REFERENCES funds(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  category_id UUID NOT NULL REFERENCES transaction_categories(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  planned_amount BIGINT NOT NULL CHECK (planned_amount > 0),
  note TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (budget_plan_id, fund_id, category_id)
);

CREATE INDEX budget_lines_budget_plan_id_idx ON budget_lines (budget_plan_id);
CREATE INDEX budget_lines_fund_id_idx ON budget_lines (fund_id);
CREATE INDEX budget_lines_category_id_idx ON budget_lines (category_id);

CREATE TABLE transfer_confirmations (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  confirmation_number VARCHAR(30) NOT NULL UNIQUE,
  payer_user_id UUID NOT NULL,
  target_cash_account_id UUID NOT NULL REFERENCES cash_accounts(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  transfer_date DATE NOT NULL,
  amount BIGINT NOT NULL CHECK (amount > 0),
  proof_file_id UUID NOT NULL REFERENCES finance_proof_files(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  note TEXT,
  status VARCHAR(15) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'APPROVED', 'REJECTED')),
  rejection_reason TEXT,
  reviewed_by UUID,
  reviewed_at TIMESTAMPTZ,
  student_payment_id UUID UNIQUE REFERENCES student_payments(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX transfer_confirmations_payer_user_id_status_idx ON transfer_confirmations (payer_user_id, status);
CREATE INDEX transfer_confirmations_status_created_at_idx ON transfer_confirmations (status, created_at);
CREATE INDEX transfer_confirmations_target_cash_account_id_idx ON transfer_confirmations (target_cash_account_id);
CREATE INDEX transfer_confirmations_proof_file_id_idx ON transfer_confirmations (proof_file_id);

CREATE TABLE transfer_confirmation_items (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  confirmation_id UUID NOT NULL REFERENCES transfer_confirmations(id) ON DELETE CASCADE ON UPDATE CASCADE,
  bill_id UUID NOT NULL REFERENCES student_bills(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  bill_item_id UUID NOT NULL REFERENCES student_bill_items(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  amount BIGINT NOT NULL CHECK (amount > 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (confirmation_id, bill_item_id)
);

CREATE INDEX transfer_confirmation_items_bill_id_idx ON transfer_confirmation_items (bill_id);
CREATE INDEX transfer_confirmation_items_bill_item_id_idx ON transfer_confirmation_items (bill_item_id);

CREATE TABLE cashier_deposits (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  deposit_number VARCHAR(30) NOT NULL UNIQUE,
  deposit_date DATE NOT NULL,
  submitted_by UUID NOT NULL,
  submitted_at TIMESTAMPTZ,
  received_by UUID,
  received_at TIMESTAMPTZ,
  total_amount BIGINT NOT NULL CHECK (total_amount > 0),
  status VARCHAR(15) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'SUBMITTED', 'RECEIVED', 'REJECTED')),
  note TEXT,
  rejection_reason TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX cashier_deposits_status_deposit_date_idx ON cashier_deposits (status, deposit_date);
CREATE INDEX cashier_deposits_submitted_by_status_idx ON cashier_deposits (submitted_by, status);

CREATE TABLE cashier_deposit_items (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  deposit_id UUID NOT NULL REFERENCES cashier_deposits(id) ON DELETE CASCADE ON UPDATE CASCADE,
  source_type VARCHAR(20) NOT NULL DEFAULT 'BILL_PAYMENT' CHECK (source_type IN ('BILL_PAYMENT', 'SAVINGS_DEPOSIT', 'CASH_INFLOW')),
  payment_id UUID REFERENCES student_payments(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  savings_transaction_id UUID REFERENCES student_savings_transactions(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  cash_transaction_id UUID REFERENCES cash_transactions(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  amount BIGINT NOT NULL CHECK (amount > 0),
  is_active BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  CONSTRAINT cashier_deposit_items_exactly_one_source_chk CHECK (
    (source_type = 'BILL_PAYMENT' AND payment_id IS NOT NULL AND savings_transaction_id IS NULL AND cash_transaction_id IS NULL)
    OR (source_type = 'SAVINGS_DEPOSIT' AND payment_id IS NULL AND savings_transaction_id IS NOT NULL AND cash_transaction_id IS NULL)
    OR (source_type = 'CASH_INFLOW' AND payment_id IS NULL AND savings_transaction_id IS NULL AND cash_transaction_id IS NOT NULL)
  ),
  UNIQUE (deposit_id, payment_id),
  UNIQUE (deposit_id, savings_transaction_id),
  UNIQUE (deposit_id, cash_transaction_id)
);

CREATE UNIQUE INDEX cashier_deposit_items_active_payment_key
  ON cashier_deposit_items (payment_id)
  WHERE is_active = true AND payment_id IS NOT NULL;
CREATE UNIQUE INDEX cashier_deposit_items_active_savings_key
  ON cashier_deposit_items (savings_transaction_id)
  WHERE is_active = true AND savings_transaction_id IS NOT NULL;
CREATE UNIQUE INDEX cashier_deposit_items_active_cash_tx_key
  ON cashier_deposit_items (cash_transaction_id)
  WHERE is_active = true AND cash_transaction_id IS NOT NULL;
CREATE INDEX cashier_deposit_items_deposit_id_idx ON cashier_deposit_items (deposit_id);
CREATE INDEX cashier_deposit_items_payment_id_idx ON cashier_deposit_items (payment_id);
CREATE INDEX cashier_deposit_items_savings_transaction_id_idx ON cashier_deposit_items (savings_transaction_id);
CREATE INDEX cashier_deposit_items_cash_transaction_id_idx ON cashier_deposit_items (cash_transaction_id);

INSERT INTO accounts (code, name, type, normal_balance, restriction, parent_id, is_posting, is_system, is_active)
VALUES
  ('1100', 'Kas dan Setara Kas', 'ASSET', 'DEBIT', NULL, NULL, false, true, true),
  ('1200', 'Piutang', 'ASSET', 'DEBIT', NULL, NULL, false, true, true),
  ('2101', 'Utang Titipan Tabungan Santri', 'LIABILITY', 'CREDIT', NULL, NULL, true, true, true),
  ('2102', 'Utang Usaha / Beban Yang Masih Harus Dibayar', 'LIABILITY', 'CREDIT', NULL, NULL, true, true, true),
  ('2109', 'Kewajiban Lain-lain', 'LIABILITY', 'CREDIT', NULL, NULL, true, true, true),
  ('3101', 'Aset Neto Tanpa Pembatasan', 'NET_ASSET', 'CREDIT', 'UNRESTRICTED', NULL, true, true, true),
  ('3201', 'Aset Neto Dengan Pembatasan', 'NET_ASSET', 'CREDIT', 'RESTRICTED', NULL, true, true, true),
  ('4101', 'Pendapatan SPP', 'REVENUE', 'CREDIT', 'UNRESTRICTED', NULL, true, true, true),
  ('4102', 'Pendapatan PPDB', 'REVENUE', 'CREDIT', 'RESTRICTED', NULL, true, true, true),
  ('4103', 'Pendapatan Ujian', 'REVENUE', 'CREDIT', 'RESTRICTED', NULL, true, true, true),
  ('4104', 'Penerimaan Infaq', 'REVENUE', 'CREDIT', 'RESTRICTED', NULL, true, true, true),
  ('4105', 'Penerimaan Shodaqoh & Donasi', 'REVENUE', 'CREDIT', 'RESTRICTED', NULL, true, true, true),
  ('4106', 'Pendapatan Dana Bantuan / BOS', 'REVENUE', 'CREDIT', 'RESTRICTED', NULL, true, true, true),
  ('4109', 'Pendapatan Lain-lain', 'REVENUE', 'CREDIT', NULL, NULL, true, true, true),
  ('4901', 'Potongan & Keringanan Biaya Santri', 'REVENUE', 'DEBIT', NULL, NULL, true, true, true),
  ('5101', 'Beban Penggajian & Honorarium', 'EXPENSE', 'DEBIT', NULL, NULL, true, true, true),
  ('5102', 'Beban Pelaksanaan Ujian & Akademik', 'EXPENSE', 'DEBIT', NULL, NULL, true, true, true),
  ('5103', 'Beban Kegiatan & Pembinaan Lomba', 'EXPENSE', 'DEBIT', NULL, NULL, true, true, true),
  ('5104', 'Beban Transportasi & Perjalanan Dinas', 'EXPENSE', 'DEBIT', NULL, NULL, true, true, true),
  ('5105', 'Beban Perlengkapan, Seragam & Buku PPDB', 'EXPENSE', 'DEBIT', NULL, NULL, true, true, true),
  ('5106', 'Beban Operasional, Sarana & Gedung', 'EXPENSE', 'DEBIT', NULL, NULL, true, true, true),
  ('5107', 'Beban Penghapusan Piutang', 'EXPENSE', 'DEBIT', NULL, NULL, true, true, true),
  ('5109', 'Beban Lain-lain', 'EXPENSE', 'DEBIT', NULL, NULL, true, true, true)
ON CONFLICT (code) DO NOTHING;

INSERT INTO accounts (code, name, type, normal_balance, restriction, parent_id, is_posting, is_system, is_active)
SELECT v.code, v.name, v.type, v.normal_balance, NULL, p.id, true, true, true
FROM (
  VALUES
    ('1101', 'Kas Tunai Bendahara', 'ASSET', 'DEBIT', '1100'),
    ('1201', 'Piutang SPP', 'ASSET', 'DEBIT', '1200'),
    ('1202', 'Piutang PPDB', 'ASSET', 'DEBIT', '1200'),
    ('1203', 'Piutang Ujian', 'ASSET', 'DEBIT', '1200'),
    ('1209', 'Piutang Santri Lainnya', 'ASSET', 'DEBIT', '1200')
) AS v(code, name, type, normal_balance, parent_code)
JOIN accounts p ON p.code = v.parent_code
ON CONFLICT (code) DO NOTHING;

INSERT INTO cash_accounts (code, name, type, coa_account_id, is_default, is_active)
SELECT 'KAS_TUNAI', 'Kas Tunai Bendahara', 'CASH', a.id, true, true
FROM accounts a
WHERE a.code = '1101'
ON CONFLICT (code) DO NOTHING;

INSERT INTO funds (code, name, restriction, kind, is_system, is_active, sort_order)
VALUES
  ('SPP', 'SPP & Operasional', 'UNRESTRICTED', 'OPERATIONAL', false, true, 1),
  ('UJIAN', 'Ujian', 'RESTRICTED', 'OPERATIONAL', false, true, 2),
  ('PPDB', 'PPDB', 'RESTRICTED', 'OPERATIONAL', false, true, 3),
  ('TABUNGAN', 'Tabungan Santri', 'RESTRICTED', 'SAVINGS', true, true, 4),
  ('INFAQ', 'Infaq', 'RESTRICTED', 'OPERATIONAL', false, true, 5),
  ('SHODAQOH', 'Shodaqoh', 'RESTRICTED', 'OPERATIONAL', false, true, 6),
  ('BOS', 'Dana Bantuan / BOS', 'RESTRICTED', 'OPERATIONAL', false, true, 7),
  ('KEGIATAN', 'Kegiatan & Kesiswaan', 'RESTRICTED', 'OPERATIONAL', false, true, 8)
ON CONFLICT (code) DO NOTHING;

INSERT INTO transaction_categories (fund_id, code, name, direction, scope, coa_account_id, is_active)
SELECT f.id, v.code, v.name, v.direction, v.scope, a.id, true
FROM (
  VALUES
    ('UJIAN', 'UANG_UJIAN', 'Uang Ujian', 'INFLOW', 'GENERAL', '4103'),
    ('UJIAN', 'HONOR_PENGAWAS', 'Uang Pengawas', 'OUTFLOW', 'INTERNAL', '5101'),
    ('UJIAN', 'PEMBUATAN_SOAL', 'Uang Pembuatan Soal', 'OUTFLOW', 'INTERNAL', '5101'),
    ('UJIAN', 'PEMERIKSAAN_SOAL', 'Uang Pemeriksaan Soal', 'OUTFLOW', 'INTERNAL', '5101'),
    ('UJIAN', 'PELAKSANAAN_UJIAN', 'Konsumsi & Pelaksanaan Ujian', 'OUTFLOW', 'EXTERNAL', '5102'),
    ('PPDB', 'PENDAFTARAN_PPDB', 'Pendaftaran PPDB', 'INFLOW', 'GENERAL', '4102'),
    ('PPDB', 'GEDUNG_PPDB', 'Biaya Gedung', 'INFLOW', 'GENERAL', '4102'),
    ('PPDB', 'SERAGAM_PPDB', 'Seragam', 'INFLOW', 'GENERAL', '4102'),
    ('PPDB', 'BUKU_PPDB', 'Buku', 'INFLOW', 'GENERAL', '4102'),
    ('PPDB', 'TAARUF_PPDB', 'Ta''aruf PPDB', 'INFLOW', 'GENERAL', '4102'),
    ('PPDB', 'ESKUL_PPDB', 'Eskul PPDB', 'INFLOW', 'GENERAL', '4102'),
    ('PPDB', 'PENGADAAN_SERAGAM_BUKU', 'Pengadaan Seragam & Buku', 'OUTFLOW', 'EXTERNAL', '5105'),
    ('PPDB', 'KEPANITIAAN_PPDB', 'Kepanitiaan & Sosialisasi PPDB', 'OUTFLOW', 'INTERNAL', '5101'),
    ('PPDB', 'SARANA_PPDB', 'Sarana & Gedung PPDB', 'OUTFLOW', 'EXTERNAL', '5106'),
    ('SPP', 'UANG_SPP', 'Uang SPP', 'INFLOW', 'GENERAL', '4101'),
    ('SPP', 'PEMASUKAN_LAINNYA', 'Pemasukan Lainnya', 'INFLOW', 'GENERAL', '4109'),
    ('SPP', 'TRANSPORT_PERJALANAN', 'Transport Perjalanan', 'OUTFLOW', 'EXTERNAL', '5104'),
    ('SPP', 'PEMBINAAN_LOMBA', 'Pembinaan Perlombaan', 'OUTFLOW', 'EXTERNAL', '5103'),
    ('SPP', 'GAJI_HONOR_PEGAWAI', 'Gaji & Honor Pegawai', 'OUTFLOW', 'INTERNAL', '5101'),
    ('SPP', 'OPERASIONAL_UTILITAS', 'Operasional & Utilitas Madrasah', 'OUTFLOW', 'EXTERNAL', '5106'),
    ('INFAQ', 'PENERIMAAN_INFAQ', 'Penerimaan Infaq', 'INFLOW', 'GENERAL', '4104'),
    ('INFAQ', 'PENYALURAN_SOSIAL_INFAQ', 'Penyaluran Sosial & Kegiatan', 'OUTFLOW', 'EXTERNAL', '5103'),
    ('INFAQ', 'PENYALURAN_SARANA_INFAQ', 'Penyaluran Sarana & Ibadah', 'OUTFLOW', 'EXTERNAL', '5106'),
    ('SHODAQOH', 'PENERIMAAN_SHODAQOH', 'Penerimaan Shodaqoh & Donasi', 'INFLOW', 'GENERAL', '4105'),
    ('SHODAQOH', 'PENYALURAN_SHODAQOH', 'Penyaluran Shodaqoh & Bantuan', 'OUTFLOW', 'EXTERNAL', '5109'),
    ('SHODAQOH', 'PENYALURAN_SARANA_SHODAQOH', 'Penyaluran Sarana Sosial', 'OUTFLOW', 'EXTERNAL', '5106'),
    ('BOS', 'PENERIMAAN_BOS', 'Penerimaan Dana BOS', 'INFLOW', 'GENERAL', '4106'),
    ('BOS', 'BELANJA_HONOR_BOS', 'Honorarium BOS', 'OUTFLOW', 'INTERNAL', '5101'),
    ('BOS', 'BELANJA_AKADEMIK_BOS', 'Belanja Akademik & ATK BOS', 'OUTFLOW', 'EXTERNAL', '5102'),
    ('BOS', 'BELANJA_OPERASIONAL_BOS', 'Belanja Operasional & Sarana BOS', 'OUTFLOW', 'EXTERNAL', '5106'),
    ('KEGIATAN', 'IURAN_KEGIATAN', 'Iuran Kegiatan Santri', 'INFLOW', 'GENERAL', '4109'),
    ('KEGIATAN', 'BELANJA_KEGIATAN', 'Pelaksanaan Kegiatan Santri', 'OUTFLOW', 'EXTERNAL', '5103')
) AS v(fund_code, code, name, direction, scope, coa_code)
JOIN funds f ON f.code = v.fund_code
JOIN accounts a ON a.code = v.coa_code
ON CONFLICT (fund_id, code) DO NOTHING;

INSERT INTO fee_types (code, name, fund_id, category_id, receivable_coa_id, revenue_coa_id, billing_cycle, default_amount, is_active)
SELECT v.code, v.name, f.id, tc.id, rec.id, rev.id, v.billing_cycle, v.default_amount, true
FROM (
  VALUES
    ('SPP_BULANAN', 'SPP Bulanan', 'SPP', 'UANG_SPP', '1201', '4101', 'MONTHLY', 150000::BIGINT),
    ('PPDB_PENDAFTARAN', 'Pendaftaran PPDB', 'PPDB', 'PENDAFTARAN_PPDB', '1202', '4102', 'ONE_TIME', 100000::BIGINT),
    ('PPDB_GEDUNG', 'Bangunan / Gedung PPDB', 'PPDB', 'GEDUNG_PPDB', '1202', '4102', 'ONE_TIME', 900000::BIGINT),
    ('PPDB_TAARUF', 'Ta''aruf PPDB', 'PPDB', 'TAARUF_PPDB', '1202', '4102', 'ONE_TIME', 150000::BIGINT),
    ('PPDB_BUKU', 'Buku Santri PPDB', 'PPDB', 'BUKU_PPDB', '1202', '4102', 'ONE_TIME', 200000::BIGINT),
    ('PPDB_SERAGAM', 'Seragam PPDB', 'PPDB', 'SERAGAM_PPDB', '1202', '4102', 'ONE_TIME', 400000::BIGINT),
    ('PPDB_ESKUL', 'Eskul PPDB', 'PPDB', 'ESKUL_PPDB', '1202', '4102', 'ONE_TIME', 100000::BIGINT),
    ('LDKS', 'LDKS', 'KEGIATAN', 'IURAN_KEGIATAN', '1209', '4109', 'ONE_TIME', 250000::BIGINT),
    ('PAT', 'PAT (Penilaian Akhir Tahun)', 'UJIAN', 'UANG_UJIAN', '1203', '4103', 'SEMESTER', 100000::BIGINT),
    ('ASAS', 'ASAS (Asesmen Sumatif Akhir Semester)', 'UJIAN', 'UANG_UJIAN', '1203', '4103', 'SEMESTER', 100000::BIGINT),
    ('UJIAN_AKHIR', 'Ujian Akhir', 'UJIAN', 'UANG_UJIAN', '1203', '4103', 'ONE_TIME', 300000::BIGINT),
    ('UJIAN', 'Biaya Ujian Semester', 'UJIAN', 'UANG_UJIAN', '1203', '4103', 'SEMESTER', 100000::BIGINT)
) AS v(code, name, fund_code, category_code, receivable_code, revenue_code, billing_cycle, default_amount)
JOIN funds f ON f.code = v.fund_code
JOIN transaction_categories tc ON tc.fund_id = f.id AND tc.code = v.category_code
JOIN accounts rec ON rec.code = v.receivable_code
JOIN accounts rev ON rev.code = v.revenue_code
ON CONFLICT (code) DO NOTHING;

INSERT INTO fee_packages (code, name, description, max_installment_semesters, is_active)
VALUES
  (
    'PAKET_PPDB_DAFTAR_ULANG',
    'Paket Daftar Ulang PPDB',
    'Paket biaya daftar ulang PPDB meliputi gedung, seragam, dan buku.',
    4,
    true
  ),
  (
    'PAKET_PPDB_LENGKAP',
    'Paket Lengkap PPDB',
    'Paket lengkap PPDB meliputi pendaftaran, bangunan, ta''aruf, buku santri, seragam, dan eskul.',
    4,
    true
  )
ON CONFLICT (code) DO NOTHING;

INSERT INTO fee_package_items (fee_package_id, fee_type_id, amount, sort_order)
SELECT fp.id, ft.id, v.amount, v.sort_order
FROM (
  VALUES
    ('PAKET_PPDB_DAFTAR_ULANG', 'PPDB_GEDUNG', 900000::BIGINT, 1),
    ('PAKET_PPDB_DAFTAR_ULANG', 'PPDB_SERAGAM', 400000::BIGINT, 2),
    ('PAKET_PPDB_DAFTAR_ULANG', 'PPDB_BUKU', 200000::BIGINT, 3),
    ('PAKET_PPDB_LENGKAP', 'PPDB_PENDAFTARAN', 100000::BIGINT, 1),
    ('PAKET_PPDB_LENGKAP', 'PPDB_GEDUNG', 900000::BIGINT, 2),
    ('PAKET_PPDB_LENGKAP', 'PPDB_TAARUF', 150000::BIGINT, 3),
    ('PAKET_PPDB_LENGKAP', 'PPDB_BUKU', 200000::BIGINT, 4),
    ('PAKET_PPDB_LENGKAP', 'PPDB_SERAGAM', 400000::BIGINT, 5),
    ('PAKET_PPDB_LENGKAP', 'PPDB_ESKUL', 100000::BIGINT, 6)
) AS v(pkg_code, fee_type_code, amount, sort_order)
JOIN fee_packages fp ON fp.code = v.pkg_code
JOIN fee_types ft ON ft.code = v.fee_type_code
ON CONFLICT (fee_package_id, fee_type_id) DO NOTHING;
