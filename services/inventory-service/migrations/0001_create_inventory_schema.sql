CREATE TABLE inventory_categories (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(50) NOT NULL UNIQUE,
  name VARCHAR(100) NOT NULL,
  parent_id UUID NULL REFERENCES inventory_categories(id) ON DELETE SET NULL,
  depreciation_rate_bps SMALLINT NOT NULL DEFAULT 0 CHECK (depreciation_rate_bps BETWEEN 0 AND 10000),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE inventory_locations (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(50) NOT NULL UNIQUE,
  name VARCHAR(100) NOT NULL,
  building VARCHAR(100) NULL,
  room VARCHAR(100) NULL,
  rack VARCHAR(50) NULL,
  description TEXT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE inventory_conditions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(50) NOT NULL UNIQUE,
  name VARCHAR(50) NOT NULL,
  is_usable BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE inventory_statuses (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(50) NOT NULL UNIQUE,
  name VARCHAR(50) NOT NULL,
  allow_transactions BOOLEAN NOT NULL DEFAULT true,
  system_key VARCHAR(32) NULL UNIQUE CHECK (
    system_key IS NULL
    OR system_key IN (
      'AVAILABLE',
      'LOAN_PENDING',
      'LOAN_APPROVED',
      'LOANED',
      'LOAN_RETURNED',
      'LOAN_REJECTED'
    )
  ),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE inventory_funding_sources (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(50) NOT NULL UNIQUE,
  name VARCHAR(100) NOT NULL,
  description TEXT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE inventory_assets (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  asset_number VARCHAR(80) NOT NULL,
  name VARCHAR(150) NOT NULL,
  category_id UUID NOT NULL REFERENCES inventory_categories(id) ON DELETE RESTRICT,
  brand VARCHAR(100) NULL,
  model VARCHAR(100) NULL,
  purchase_date DATE NOT NULL,
  purchase_price BIGINT NOT NULL CHECK (purchase_price >= 0),
  useful_life_months INTEGER NOT NULL DEFAULT 0 CHECK (useful_life_months >= 0),
  funding_source_id UUID NULL REFERENCES inventory_funding_sources(id) ON DELETE SET NULL,
  image_url TEXT NULL,
  notes TEXT NULL,
  next_unit_seq INTEGER NOT NULL DEFAULT 0 CHECK (next_unit_seq >= 0),
  version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX inventory_assets_active_asset_number_key
  ON inventory_assets (asset_number)
  WHERE deleted_at IS NULL;

CREATE INDEX inventory_assets_category_idx
  ON inventory_assets (category_id)
  WHERE deleted_at IS NULL;

CREATE INDEX inventory_assets_funding_source_idx
  ON inventory_assets (funding_source_id)
  WHERE deleted_at IS NULL;

CREATE INDEX inventory_assets_created_idx
  ON inventory_assets (created_at DESC, id ASC)
  WHERE deleted_at IS NULL;

CREATE TABLE inventory_asset_units (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  asset_id UUID NOT NULL REFERENCES inventory_assets(id) ON DELETE CASCADE,
  unit_number VARCHAR(100) NOT NULL,
  barcode VARCHAR(100) NULL,
  current_book_value BIGINT NOT NULL CHECK (current_book_value >= 0),
  condition_id UUID NOT NULL REFERENCES inventory_conditions(id) ON DELETE RESTRICT,
  status_id UUID NOT NULL REFERENCES inventory_statuses(id) ON DELETE RESTRICT,
  location_id UUID NOT NULL REFERENCES inventory_locations(id) ON DELETE RESTRICT,
  custodian_id UUID NULL,
  notes TEXT NULL,
  version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX inventory_asset_units_active_unit_number_key
  ON inventory_asset_units (unit_number)
  WHERE deleted_at IS NULL;

CREATE UNIQUE INDEX inventory_asset_units_active_barcode_key
  ON inventory_asset_units (barcode)
  WHERE barcode IS NOT NULL AND deleted_at IS NULL;

CREATE INDEX inventory_asset_units_asset_idx
  ON inventory_asset_units (asset_id)
  WHERE deleted_at IS NULL;

CREATE INDEX inventory_asset_units_status_idx
  ON inventory_asset_units (status_id)
  WHERE deleted_at IS NULL;

CREATE INDEX inventory_asset_units_condition_idx
  ON inventory_asset_units (condition_id)
  WHERE deleted_at IS NULL;

CREATE INDEX inventory_asset_units_location_idx
  ON inventory_asset_units (location_id)
  WHERE deleted_at IS NULL;

CREATE TABLE inventory_transaction_types (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(50) NOT NULL UNIQUE,
  name VARCHAR(50) NOT NULL,
  direction VARCHAR(10) NOT NULL CHECK (direction IN ('IN', 'OUT', 'NONE')),
  description TEXT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE inventory_histories (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  operation_key VARCHAR(100) NULL UNIQUE,
  unit_id UUID NOT NULL REFERENCES inventory_asset_units(id) ON DELETE CASCADE,
  transaction_type_id UUID NOT NULL REFERENCES inventory_transaction_types(id) ON DELETE RESTRICT,
  previous_condition_id UUID NULL,
  new_condition_id UUID NULL,
  previous_status_id UUID NULL,
  new_status_id UUID NULL,
  previous_location_id UUID NULL,
  new_location_id UUID NULL,
  previous_custodian_id UUID NULL,
  new_custodian_id UUID NULL,
  note TEXT NULL,
  changed_by_id UUID NOT NULL,
  changed_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX inventory_histories_unit_changed_idx
  ON inventory_histories (unit_id, changed_at DESC, id ASC);

CREATE INDEX inventory_histories_changed_idx
  ON inventory_histories (changed_at DESC, id ASC);

CREATE TABLE approval_workflows (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(100) NOT NULL UNIQUE,
  target_entity VARCHAR(100) NOT NULL,
  description TEXT NULL,
  is_active BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX approval_workflows_one_active_per_target_key
  ON approval_workflows (target_entity)
  WHERE is_active = true;

CREATE TABLE approval_steps (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  workflow_id UUID NOT NULL REFERENCES approval_workflows(id) ON DELETE CASCADE,
  step_sequence INTEGER NOT NULL CHECK (step_sequence >= 1),
  approver_role_code VARCHAR(50) NOT NULL,
  is_mandatory BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT approval_steps_workflow_seq_key UNIQUE (workflow_id, step_sequence)
);

CREATE TABLE approval_instances (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  workflow_id UUID NOT NULL REFERENCES approval_workflows(id) ON DELETE RESTRICT,
  reference_id UUID NOT NULL,
  current_step_sequence INTEGER NOT NULL DEFAULT 1 CHECK (current_step_sequence >= 1),
  status_id UUID NOT NULL REFERENCES inventory_statuses(id) ON DELETE RESTRICT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX approval_instances_queue_idx
  ON approval_instances (status_id, workflow_id, current_step_sequence);

CREATE INDEX approval_instances_reference_idx
  ON approval_instances (reference_id);

CREATE TABLE approval_logs (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  instance_id UUID NOT NULL REFERENCES approval_instances(id) ON DELETE CASCADE,
  step_sequence INTEGER NOT NULL CHECK (step_sequence >= 1),
  approver_id UUID NOT NULL,
  action_id UUID NOT NULL,
  note TEXT NULL,
  consequence_type VARCHAR(20) NOT NULL DEFAULT 'NONE' CHECK (consequence_type IN ('NONE', 'FINAL_APPROVAL', 'REJECTION')),
  consequence_status VARCHAR(20) NOT NULL DEFAULT 'NOT_REQUIRED' CHECK (consequence_status IN ('NOT_REQUIRED', 'PENDING', 'COMPLETED', 'FAILED')),
  consequence_error TEXT NULL,
  consequence_updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT approval_logs_instance_seq_key UNIQUE (instance_id, step_sequence)
);

CREATE TABLE inventory_loans (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  loan_number VARCHAR(50) NOT NULL UNIQUE,
  requester_id UUID NOT NULL,
  expected_return_date DATE NOT NULL,
  actual_return_date DATE NULL,
  purpose TEXT NOT NULL,
  status_id UUID NOT NULL REFERENCES inventory_statuses(id) ON DELETE RESTRICT,
  workflow_instance_id UUID NULL REFERENCES approval_instances(id) ON DELETE SET NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX inventory_loans_status_idx
  ON inventory_loans (status_id);

CREATE INDEX inventory_loans_requester_idx
  ON inventory_loans (requester_id);

CREATE INDEX inventory_loans_active_expected_return_idx
  ON inventory_loans (expected_return_date)
  WHERE actual_return_date IS NULL;

CREATE INDEX inventory_loans_created_idx
  ON inventory_loans (created_at DESC, id ASC);

CREATE TABLE inventory_loan_items (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  loan_id UUID NOT NULL REFERENCES inventory_loans(id) ON DELETE CASCADE,
  unit_id UUID NOT NULL REFERENCES inventory_asset_units(id) ON DELETE RESTRICT,
  returned_condition_id UUID NULL REFERENCES inventory_conditions(id) ON DELETE RESTRICT,
  notes TEXT NULL,
  CONSTRAINT inventory_loan_items_loan_unit_key UNIQUE (loan_id, unit_id)
);

CREATE TABLE inventory_asset_counters (
  prefix VARCHAR(80) PRIMARY KEY,
  last_seq INTEGER NOT NULL CHECK (last_seq >= 0)
);

CREATE TABLE inventory_loan_counters (
  loan_date DATE PRIMARY KEY,
  last_seq INTEGER NOT NULL CHECK (last_seq >= 0)
);

INSERT INTO inventory_statuses (id, code, name, allow_transactions, system_key) VALUES
  ('10000000-0000-0000-0000-000000000001', 'AVAILABLE', 'Available', true, 'AVAILABLE'),
  ('10000000-0000-0000-0000-000000000002', 'LOAN_PENDING', 'Loan Pending', false, 'LOAN_PENDING'),
  ('10000000-0000-0000-0000-000000000003', 'LOAN_APPROVED', 'Loan Approved', false, 'LOAN_APPROVED'),
  ('10000000-0000-0000-0000-000000000004', 'LOANED', 'Loaned', false, 'LOANED'),
  ('10000000-0000-0000-0000-000000000005', 'LOAN_RETURNED', 'Loan Returned', false, 'LOAN_RETURNED'),
  ('10000000-0000-0000-0000-000000000006', 'LOAN_REJECTED', 'Loan Rejected', false, 'LOAN_REJECTED')
ON CONFLICT DO NOTHING;

INSERT INTO inventory_transaction_types (id, code, name, direction) VALUES
  ('20000000-0000-0000-0000-000000000001', 'TX-LOAN-OUT', 'Loan Out', 'OUT'),
  ('20000000-0000-0000-0000-000000000002', 'TX-LOAN-IN', 'Loan In', 'IN'),
  ('20000000-0000-0000-0000-000000000003', 'TX-LOAN-CANCEL', 'Loan Cancelled', 'NONE')
ON CONFLICT DO NOTHING;

INSERT INTO inventory_categories (code, name) VALUES
  ('ELECTRONICS', 'Elektronik'),
  ('FURNITURE', 'Mebel'),
  ('BOOKS', 'Buku'),
  ('SPORTS', 'Alat Olahraga'),
  ('LABORATORY', 'Alat Laboratorium'),
  ('VEHICLES', 'Kendaraan'),
  ('OFFICE', 'Peralatan Kantor')
ON CONFLICT (code) DO NOTHING;

INSERT INTO inventory_conditions (code, name, is_usable) VALUES
  ('GOOD', 'Baik', true),
  ('MINOR_DAMAGE', 'Rusak Ringan', true),
  ('MAJOR_DAMAGE', 'Rusak Berat', false)
ON CONFLICT (code) DO NOTHING;

INSERT INTO inventory_funding_sources (code, name) VALUES
  ('BOS', 'BOS'),
  ('FOUNDATION', 'Yayasan'),
  ('COMMITTEE', 'Komite'),
  ('GRANT', 'Hibah/Donasi'),
  ('GOVERNMENT', 'Pemerintah (APBN/APBD)')
ON CONFLICT (code) DO NOTHING;
