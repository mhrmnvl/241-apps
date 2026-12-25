# academic-service

## Purpose

Owns academic structure, curriculum, scheduling, and reference lists for MTs Persis 241 Al-Ikhlash: academic settings, academic years, semesters, semester rollovers, grades, subjects, subject layouts, curricula, classrooms, homeroom supervisors and structures, teaching assignments, time slots and schedules, academic calendars, extracurriculars, achievements, public summary, and 17 standardized reference lists.

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service`, `employee-service`, `student-service`.
- PostgreSQL 16 (its own `academic` database).

## Rules of this service

- All 17 `SIMPLE_LISTS` reference tables are dispatched via a closed static allowlist enum (`SimpleListKind`), never raw dynamic table names.
- Schedule batch upsert (`PUT /schedules/by-classroom/{id}/batch`), bulk calendar deletion (`DELETE /academic-calendars/bulk`), and active year/semester toggles run atomically in PostgreSQL transactions.
- Rollover and batch schedule routes run under `ROLLOVER_REQUEST_TIMEOUT` (default 60s).

## Good to know

- Demo/dev CLI seeds (`--seed-reference-data`, `--seed-timetable`) refuse to run when `NODE_ENV=production`.
