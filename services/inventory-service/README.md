# inventory-service

## Purpose

Owns school asset and logistics inventory for MTs Persis 241 Al-Ikhlash: reference data (categories, locations, conditions, statuses, funding sources), parent assets and numbered physical units, asset loan circulation and movement histories, configurable multi-step loan approval workflows, and operational dashboards.

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503 for token introspection, best-effort post-commit audit logging): `identity-service`.
- PostgreSQL 16 (its own `inventory` database).

## Rules of this service

- `GET /inventory/assets` accepts `includeUnits=false` for lists that need only the totals in `_count` (`units`, `available`); the default stays `true`.
- Approval authorization uses the Decision 1A separation-of-duties model: `GET /inventory/approvals` (`inventory-approvals.read`, optional `?roleCode=` filter, paged with `page` and `limit`) and `POST /inventory/approvals/{id}/action` (`inventory-approvals.update`) forbid self-approval (`loan.requester_id != caller_id`) and forbid the same user from acting on more than one step of the same approval instance (`403`). `approval_steps.approver_role_code` is preserved in the database, workflow DTOs, and `GET /inventory/workflows/role-usage` (`roles.read` for `admin-web`). Identity grants `inventory-approvals.update` by default only to `INVENTORY_ADMIN` and `VICE_PRINCIPAL_FACILITIES`, so either may decide any step.
- Numbering, asset/unit creation and soft-delete, loan creation/return, and approval step consequences run in single atomic PostgreSQL transactions with `SELECT ... FOR UPDATE` locks and atomic counter tables (`inventory_asset_counters`, `inventory_loan_counters`).
- Monetary values (`purchase_price`, `current_book_value`) are stored as integer Rupiah (`BIGINT` / `i64`); category depreciation is stored as basis points (`depreciation_rate_bps` `SMALLINT` `0..=10000`) and exposed as `depreciationRatePercent`.
- Active asset numbers, unit numbers, and barcodes use partial unique indexes (`WHERE deleted_at IS NULL`); soft-deleting an asset or unit is blocked (`409 ASSET_HAS_BUSY_UNITS` or `409 UNIT_BUSY`) while any targeted unit is in `LOAN_PENDING` or `LOANED`.
- Dashboard loan metrics count `actual_return_date IS NULL` loans with `system_key = 'LOAN_APPROVED'`, with overdue derived from `expected_return_date < today_jakarta` (`Asia/Jakarta`).
