# student-service

## Purpose

Owns student records, exam participant numbers, parents/guardians, classroom enrollments, semester rollover, graduation and hold tracking, grade promotions, and bulk Excel import/export for MTs Persis 241 Al-Ikhlash.

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service`, `academic-service`, `assessment-service`.
- PostgreSQL 16 (its own `student` database).

## Rules of this service

- Provisioned student accounts hash passwords with Argon2id (`m=19456`, `t=2`, `p=1`) under `PASSWORD_HASH_CONCURRENCY` semaphore.
- Bulk `.xlsx` import/export and import templates use pure-Rust `calamine` + `rust_xlsxwriter` (with hidden `Referensi` sheet for dropdown validation); bulk routes use `BULK_REQUEST_TIMEOUT` (default 60s).
- Staff use the `students.*` permissions; a student reads their own data with `/students/me` and `students.read-own`.
