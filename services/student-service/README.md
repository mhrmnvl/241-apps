# student-service

## Purpose

Owns student records, exam participant numbers, parents/guardians, classroom enrollments, semester rollover, graduation and hold tracking, grade promotions, and bulk Excel import/export for MTs Persis 241 Al-Ikhlash (53 paths / 68 operations).

Port `3900` locally; database `student` (7 tables).

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service`, `academic-service`, `assessment-service`.
- PostgreSQL 16 (its own `student` database).

## Rules specific to this package

- Provisioned student accounts hash passwords with Argon2id (`m=19456`, `t=2`, `p=1`) under `PASSWORD_HASH_CONCURRENCY` semaphore.
- Bulk `.xlsx` import/export and import templates use pure-Rust `calamine` + `rust_xlsxwriter` (with hidden `Referensi` sheet for dropdown validation); bulk routes use `BULK_REQUEST_TIMEOUT_SECS` (default 60s).
- Local pagination allows `limit` `1..=1000` (default 10) for legacy academic picker/classroom compatibility without altering `platform-core`.
- Zero role-name branching; staff access uses `students.*` permissions and student self-service uses `/students/me` + `students.read-own`.

## Gotchas

- Run `student-service --migrate` before starting on a fresh database.
- `distroless/cc` has no shell or `curl`; container health checks run `student-service --healthcheck`.
- Regenerate `contracts/student/openapi.json` via `cargo run -p student-service --bin student-emit-openapi -- --write contracts/student/openapi.json` after any DTO or route change.

## Open work

- Production VPS registration (`services.json`, `compose.yaml`, `lock.json`) is deferred until full cutover.
