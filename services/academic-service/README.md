# academic-service

## Purpose

Owns academic structure, curriculum, scheduling, and reference lists for MTs Persis 241 Al-Ikhlash: academic settings, academic years, semesters, semester rollovers, grades, subjects, subject layouts, curricula, classrooms, homeroom supervisors and structures, teaching assignments, time slots and schedules, academic calendars, extracurriculars, achievements, public summary, and 17 standardized reference lists (179 paths / 284 operations).

Port `3200` locally; database `academic` (41 tables, idempotent baseline seed for `academic_settings` and 17 simple lists in `0001_create_academic_schema.sql`).

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service`, `hr-service`, `student-service`.
- PostgreSQL 16 (its own `academic` database).

## Rules specific to this package

- All 17 `SIMPLE_LISTS` reference tables are dispatched via a closed static allowlist enum (`SimpleListKind`), never raw dynamic table names.
- Schedule batch upsert (`PUT /schedules/classroom/{id}/batch`), bulk calendar deletion (`DELETE /academic-calendars/bulk`), and active year/semester toggles run atomically in PostgreSQL transactions.
- Rollover and batch schedule routes run under `ROLLOVER_REQUEST_TIMEOUT_SECS` (default 60s); local pagination permits `limit` `1..=1000` for legacy frontend compatibility.
- Zero role-name branching; permissions are checked via `platform_core::access_control::assert_permissions`.

## Gotchas

- Run `academic-service --migrate` before starting on a fresh database.
- Demo/dev CLI seeds (`--seed-reference-data`, `--seed-timetable`) refuse to run when `NODE_ENV=production`.
- `distroless/cc` has no shell or `curl`; container health checks run `academic-service --healthcheck`.
- Regenerate `contracts/academic/openapi.json` via `cargo run -p academic-service --bin academic-emit-openapi -- --write contracts/academic/openapi.json` after any DTO or route change.

## Open work

- `academic-web` migration and production VPS registration (`services.json`, `compose.yaml`, `lock.json`) are deferred until full cutover.
