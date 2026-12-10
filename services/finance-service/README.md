# finance-service

## Purpose

Owns fund accounting, student billing, collections, savings, RAPBM budgeting, financial integrations, and ISAK 35 reporting for MTs Persis 241 Al-Ikhlash: chart of accounts, cash/bank accounts, operational and savings funds, transaction categories, fiscal periods, immutable double-entry journals, cash transactions with approval workflow, cash and fund transfers, fee configurations, student/applicant billing (including bulk SPP), bill payments, student self-service transfer confirmations, multi-source cashier deposits, student savings, PPDB/payroll pull integrations, RAPBM budget plans with realization export, dashboard analytics, 11 financial reports, and 9 `.xlsx` report exports (99 paths / 122 operations).

Port `4200` locally; database `finance` (29 tables, idempotent reference seed for 28 COA accounts, 1 default cash account, 8 funds, 32 categories, 12 fee types, and 2 fee packages in `0001_create_finance_schema.sql`).

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service`, `academic-service`, `student-service`, `hr-service`, and optional `admission-service` (`ADMISSION_SERVICE_URL`).
- Object storage over S3 (`platform_core::storage::HttpS3Storage`) for proof attachments (`PDF`, `JPG`, `PNG`, max 5 MiB).
- PostgreSQL 16 (its own `finance` database).

## Rules specific to this package

- All monetary amounts are integer Rupiah (`BIGINT` / `i64`) across database, domain arithmetic (`HALF_UP_RUPIAH` via `i128`), and JSON API responses; floating-point numbers appear only on the five non-monetary 2-decimal display percentage fields (`absorptionPercent`, `inflowRealizationPercent`, `outflowAbsorptionPercent`, `activeBudgetAbsorptionPercent`, `progressPercent`).
- Posted journal entries are immutable and corrected solely through linked reversal entries (`REVERSAL`); advisory locks are always acquired in lexicographical order to prevent deadlocks across periods, cash accounts, funds, sequences, and budgets.
- All 99 routes enforce explicit `finance-*` permissions (38 permissions total, zero role-name branching) and record 34 financial audit actions post-commit.
- Router is tiered explicitly: standard JSON/downloads (`1 MiB`, 15s), proof uploads (`6 MiB`, 15s), and bulk/export/mass-posting (`1 MiB`, `BULK_REQUEST_TIMEOUT_SECS` default 60s).

## Gotchas

- Run `finance-service --migrate` before starting on a fresh database.
- `ADMISSION_SERVICE_URL` is optional: the service boots normally when blank, and only admission-dependent routes return `503 Service Unavailable`.
- `distroless/cc` has no shell or `curl`; container health checks run `finance-service --healthcheck`.
- Regenerate `contracts/finance/openapi.json` via `cargo run -p finance-service --bin finance-emit-openapi -- --write contracts/finance/openapi.json` after any DTO or route change.

## Open work

- `finance-web` migration and production VPS registration (`services.json`, `compose.yaml`, `lock.json`) are deferred until full cutover.
