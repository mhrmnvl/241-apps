# admission-service

## Purpose

Owns PPDB (Penerimaan Peserta Didik Baru) admissions for MTs Persis 241 Al-Ikhlash: public registration and landing CMS, PDF brochure downloads, applicant portal and notifications, document review queues, quota-checked payment verification with automatic wave rollover, decision and late-document tracking, NIS composition/locking with two-pass student sync, enrollment handover, and internal `finance-service` lookup endpoints (79 paths / 93 operations including `/health`).

Port `3700` locally; database `admission` (16 tables, idempotent seed for 7 default `admission_document_types` in `0001_create_admission_schema.sql`).

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service` (introspection, accounts, religions, 4-level Kemendagri regions, audit logs), `academic-service` (academic years, semesters, active grades, 17 reference lists), and optional `student-service` (`STUDENT_SERVICE_URL`, forwards caller Bearer token on `/students/enroll` and `PATCH /students/{id}`).
- Object storage over S3 (`platform_core::storage::HttpS3Storage`) for applicant documents/attachments/payment proofs (`JPG`/`PNG`/`PDF`, max 5 MiB), brochure downloads (`PDF`, max 5 MiB), and landing images (`JPG`/`PNG`/`WebP`, max 5 MiB and <= 40M pixels).
- PostgreSQL 16 (its own `admission` database).

## Rules specific to this package

- Public `POST /admissions/register` applies a bounded per-IP fixed-window rate limiter (`TRUST_PROXY`, `REGISTER_RATE_LIMIT_PER_MIN`, `REGISTER_RATE_LIMIT_WINDOW_SECS`) and Argon2id hashing (`m=19456`, `t=2`, `p=1`) under a 2-permit semaphore (`spawn_blocking`); failed DB transactions trigger compensating account deprovisioning in `identity-service`.
- Registration sequence increment, payment verification/rollover, document/decision transitions, and `ACCEPTED -> ENROLLING -> ENROLLED` handovers use short transactions (`SELECT ... FOR UPDATE` and `pg_advisory_xact_lock`, never `pg_advisory_lock`) and never hold database locks across outbound HTTP calls.
- Registration fees and payment amounts are integer Rupiah (`BIGINT` / `i64`); late-document deadlines (`limitDate`, `overdueAfter`) and active wave dates are evaluated in `Asia/Jakarta`.
- All protected endpoints enforce 39 explicit `admissions.*` / `admission-*.*` permissions (zero role-name branching), internal endpoints enforce `ProvisioningToken` (`x-provisioning-token`), and admin mutations record post-commit audit logs via `safe_write_audit`.
- Router is tiered explicitly: standard JSON/streaming (`1 MiB`, 15s), multipart uploads (`6 MiB`, 30s), and bulk/fan-out routes (`1 MiB`, `BULK_REQUEST_TIMEOUT_SECS` default 60s).

## Gotchas

- Run `admission-service --migrate` before starting on a fresh database.
- `STUDENT_SERVICE_URL` is optional: the service boots normally when blank, and enrollment/NIS-sync routes return `503 Service Unavailable` until configured.
- `distroless/cc` has no shell or `curl`; container health checks run `admission-service --healthcheck`.
- Regenerate `contracts/admission/openapi.json` via `cargo run -p admission-service --bin admission-emit-openapi -- --write contracts/admission/openapi.json` after any DTO or route change, then run `bun run api:generate`.

## Open work

- `admission-web` migration and production VPS registration (`services.json`, `compose.yaml`, `lock.json`) are deferred until full cutover.
