# presence-service

## Purpose

Owns madrasah gate presence and attendance for MTs Persis 241 Al-Ikhlash: gate scanner devices, card credentials, scan ingestion with kiosk cookie pairing and offline batching, daily presence records and manual corrections, monthly recaps and exports, work patterns and effective-dated assignments, non-working days, leave types/requests/balances, teacher-recorded student absences, attendance period locks, and presence dashboards (44 paths / 57 operations including `GET /health`).

Port `3400` locally; database `presence` (14 tables, idempotent 8-row baseline seed for `leave_types` in `0001_create_presence_schema.sql`).

## Depends on

- Workspace crate: `platform-core`.
- Upstream service over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service` only (`POST /auth/introspect`, `POST /audit-logs`, `POST /profiles/names`).
- PostgreSQL 16 (its own `presence` database).
- Downstream consumers (`x-provisioning-token`): `hr-service` and `assessment-service`.

## Rules specific to this package

- Strict roster independence: zero calls to `hr-service`, `academic-service`, or `student-service`, zero HR/academic table or role identifiers, and zero role-name branching.
- Closed attendance periods reject manual daily record writes, leave approvals, and student absences (`409 ATTENDANCE_PERIOD_CLOSED`), and record gate scans as `REJECTED_STALE`.
- Gate kiosk endpoints use `AuthenticatedDevice` (`Authorization: Bearer <token>` or `HttpOnly` cookie `presence_device`, SHA-256 + constant-time verification); `POST /presence/scans` enforces `FUTURE_SCAN_TOLERANCE_SECONDS = 30`, `MAX_OFFLINE_WINDOW_HOURS = 8`, `DUPLICATE_SCAN_WINDOW_SECONDS = 60`, and `(device_id, client_event_id)` idempotency.
- Profile-sorted lists, recaps, internal batch queries, and bulk ingestion (`POST /presence/scans/batch`, `POST /presence/non-working-days/bulk`) run on `bulk_routes` under `BULK_REQUEST_TIMEOUT_SECS` (default 60s, clamped `15..=300`) and a 2 MiB body limit (vs 1 MiB on standard routes).

## Gotchas

- Run `presence-service --migrate` before starting on a fresh database.
- `distroless/cc` has no shell or `curl`; container health checks run `presence-service --healthcheck`.
- Regenerate `contracts/presence/openapi.json` via `cargo run -p presence-service --bin presence-emit-openapi -- --write contracts/presence/openapi.json` after any DTO or route change.
- `COOKIE_SECURE` defaults to `true` when `APP_ENV=production` or `NODE_ENV=production` and `false` otherwise.

## Open work

- `presence-web` / `hr-web` consumer integration and production VPS registration (`services.json`, `compose.yaml`, `lock.json`) are deferred until full cutover.
