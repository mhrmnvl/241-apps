SELECT 'rejected' AS kind, 'depreciation rate from 0 to 100 percent' AS query, 'inventory_categories' AS "table", id
FROM inventory_categories WHERE depreciation_rate_percent NOT BETWEEN 0 AND 100
UNION ALL
SELECT 'note' AS kind, 'unit number without a sequence', 'inventory_asset_units', id
FROM inventory_asset_units WHERE unit_number !~ '-[0-9]{1,9}$'
ORDER BY query, id;

WITH generated AS (
  SELECT 'rejected' AS kind, 'CHECK (current_step_sequence >= 1)' AS query, 'approval_instances' AS "table", row_id FROM (SELECT id::text AS row_id FROM "approval_instances" WHERE ((current_step_sequence >= 1)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'status_id exists in inventory_statuses' AS query, 'approval_instances' AS "table", row_id FROM (SELECT id::text AS row_id FROM "approval_instances" WHERE "status_id" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "inventory_statuses" p WHERE p."id" = "approval_instances"."status_id")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (step_sequence >= 1)' AS query, 'approval_logs' AS "table", row_id FROM (SELECT id::text AS row_id FROM "approval_logs" WHERE ((step_sequence >= 1)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (step_sequence >= 1)' AS query, 'approval_steps' AS "table", row_id FROM (SELECT id::text AS row_id FROM "approval_steps" WHERE ((step_sequence >= 1)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (target_entity) where is_active = true' AS query, 'approval_workflows' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY target_entity) AS n FROM "approval_workflows" WHERE is_active = true AND (target_entity) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rounded' AS kind, 'current_book_value is a whole number' AS query, 'inventory_asset_units' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_asset_units" WHERE "current_book_value" <> trunc("current_book_value")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (current_book_value >= 0)' AS query, 'inventory_asset_units' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_asset_units" WHERE ((current_book_value >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (version >= 1)' AS query, 'inventory_asset_units' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_asset_units" WHERE ((version >= 1)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (barcode) where barcode IS NOT NULL AND deleted_at IS NULL' AS query, 'inventory_asset_units' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY barcode) AS n FROM "inventory_asset_units" WHERE barcode IS NOT NULL AND deleted_at IS NULL AND (barcode) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (unit_number) where deleted_at IS NULL' AS query, 'inventory_asset_units' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY unit_number) AS n FROM "inventory_asset_units" WHERE deleted_at IS NULL AND (unit_number) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rounded' AS kind, 'purchase_price is a whole number' AS query, 'inventory_assets' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_assets" WHERE "purchase_price" <> trunc("purchase_price")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (purchase_price >= 0)' AS query, 'inventory_assets' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_assets" WHERE ((purchase_price >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (useful_life_months >= 0)' AS query, 'inventory_assets' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_assets" WHERE ((useful_life_months >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (version >= 1)' AS query, 'inventory_assets' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_assets" WHERE ((version >= 1)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (asset_number) where deleted_at IS NULL' AS query, 'inventory_assets' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY asset_number) AS n FROM "inventory_assets" WHERE deleted_at IS NULL AND (asset_number) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'returned_condition_id exists in inventory_conditions' AS query, 'inventory_loan_items' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_loan_items" WHERE "returned_condition_id" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "inventory_conditions" p WHERE p."id" = "inventory_loan_items"."returned_condition_id")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'unique (loan_id, unit_id)' AS query, 'inventory_loan_items' AS "table", row_id FROM (SELECT id::text AS row_id, count(*) OVER (PARTITION BY loan_id, unit_id) AS n FROM "inventory_loan_items" WHERE (loan_id) IS NOT NULL AND (unit_id) IS NOT NULL) x WHERE n > 1
  UNION ALL
  SELECT 'rejected' AS kind, 'status_id exists in inventory_statuses' AS query, 'inventory_loans' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_loans" WHERE "status_id" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "inventory_statuses" p WHERE p."id" = "inventory_loans"."status_id")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'workflow_instance_id exists in approval_instances' AS query, 'inventory_loans' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_loans" WHERE "workflow_instance_id" IS NOT NULL AND NOT EXISTS (SELECT 1 FROM "approval_instances" p WHERE p."id" = "inventory_loans"."workflow_instance_id")) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (direction = ANY (ARRAY[''IN'', ''OUT'', ''NONE'']))' AS query, 'inventory_transaction_types' AS "table", row_id FROM (SELECT id::text AS row_id FROM "inventory_transaction_types" WHERE ((direction::text = ANY (ARRAY['IN'::character varying, 'OUT'::character varying, 'NONE'::character varying]::text[]))) IS FALSE) x
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
