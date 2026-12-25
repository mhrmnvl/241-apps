# employee-service

## Purpose

Owns the employees and the payroll for MTs Persis 241 Al-Ikhlash: employment types, position categories, positions, employee records, position assignments, `.xlsx` bulk import/export, salary components, effective-dated salary assignments, payroll runs, and payslips (42 paths / 60 operations).

Port `3800` locally; database `employee` (10 tables, idempotent reference seed in `0001_create_hr_schema.sql`).

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service`, `academic-service`, `presence-service`.
- PostgreSQL 16 (its own `employee` database).

## Rules specific to this package

- All payroll monetary values are integer Rupiah (`BIGINT` / `i64`) in database, domain arithmetic (`HALF_UP_RUPIAH`), and JSON API responses.
- Payroll runs enforce `DRAFT -> SUBMITTED -> APPROVED` with maker-checker separation (`created_by_id != approved_by_id`) and closed attendance period checks.
- All 17 public payroll routes enforce explicit `payroll-*` permissions and record 7 `payroll.*` audit events (including `payroll.payslip.denied` on 403).
- `positions.code` marks the official positions (`PRINCIPAL`, `VICE_PRINCIPAL_CURRICULUM`, `VICE_PRINCIPAL_STUDENT_AFFAIRS`, `TREASURER`); each code belongs to one position. `GET /employees/officials` names their active holders, the main position first and then the newest. Report cards, letters and exam documents read the names there.
- `POST /employees/bulk-import` is strictly read-only preview (never creates unknown `employment_types`); bulk routes use `BULK_REQUEST_TIMEOUT` (default 60s).

## Gotchas

- Run `employee-service --migrate` before starting on a fresh database.
- `distroless/cc` has no shell or `curl`; container health checks run `employee-service --healthcheck`.
- Regenerate `contracts/employee/openapi.json` via `cargo run -p employee-service --bin employee-emit-openapi -- --write contracts/employee/openapi.json` after any DTO or route change.
