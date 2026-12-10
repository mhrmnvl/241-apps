# hr-service

## Purpose

Owns HR and payroll for MTs Persis 241 Al-Ikhlash: employment types, position categories, positions, employee records, position assignments, `.xlsx` bulk import/export, salary components, effective-dated salary assignments, payroll runs, and payslips (41 paths / 59 operations).

Port `3800` locally; database `hr` (10 tables, idempotent reference seed in `0001_create_hr_schema.sql`).

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service`, `academic-service`, `presence-service`.
- PostgreSQL 16 (its own `hr` database).

## Rules specific to this package

- All payroll monetary values are integer Rupiah (`BIGINT` / `i64`) in database, domain arithmetic (`HALF_UP_RUPIAH`), and JSON API responses.
- Payroll runs enforce `DRAFT -> SUBMITTED -> APPROVED` with maker-checker separation (`createdBy != approvedBy`) and closed attendance period checks.
- All 17 public payroll routes enforce explicit `payroll-*` permissions and record 7 `payroll.*` audit events (including `payroll.payslip.denied` on 403).
- `POST /employees/bulk-import` is strictly read-only preview (never creates unknown `employment_types`); bulk routes use `BULK_REQUEST_TIMEOUT_SECS` (default 60s).

## Gotchas

- Run `hr-service --migrate` before starting on a fresh database.
- `distroless/cc` has no shell or `curl`; container health checks run `hr-service --healthcheck`.
- Regenerate `contracts/hr/openapi.json` via `cargo run -p hr-service --bin hr-emit-openapi -- --write contracts/hr/openapi.json` after any DTO or route change.

## Open work

- `hr-web` migration and production VPS registration (`services.json`, `compose.yaml`, `lock.json`) are deferred until full cutover.
