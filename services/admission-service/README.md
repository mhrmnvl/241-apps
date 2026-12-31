# admission-service

## Purpose

Owns PPDB (Penerimaan Peserta Didik Baru) admissions for MTs Persis 241 Al-Ikhlash: public registration and landing CMS, PDF brochure downloads, applicant portal and notifications, document review queues, quota-checked payment verification with automatic wave rollover, decision and late-document tracking, NIS composition/locking with two-pass student sync, enrollment handover, and internal `finance-service` lookup endpoints.

## Depends on

- Workspace crate: `service-kit`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service` (introspection, accounts, religions, 4-level Kemendagri regions, audit logs), `academic-service` (academic years, semesters, active grades, 17 reference lists), and optional `student-service` (`STUDENT_SERVICE_URL`, forwards caller Bearer token on `/students/enroll` and `PATCH /students/{id}`).
- Object storage over S3 (`service_kit::storage::HttpS3Storage`) for applicant documents/attachments/payment proofs (`JPG`/`PNG`/`PDF`, max 5 MiB), brochure downloads (`PDF`, max 5 MiB), and landing images (`JPG`/`PNG`/`WebP`, max 5 MiB and <= 40M pixels).
- PostgreSQL 16 (its own `admission` database).

## Rules of this service

- Public `POST /admissions/register` applies a bounded per-IP fixed-window rate limiter (`TRUST_PROXY`, `REGISTER_RATE_LIMIT_PER_MIN`, `REGISTER_RATE_LIMIT_WINDOW`) and Argon2id hashing (`m=19456`, `t=2`, `p=1`) under a 2-permit semaphore (`spawn_blocking`); failed DB transactions trigger compensating account deprovisioning in `identity-service`.
- Registration sequence increment, payment verification/rollover, document/decision transitions, and `ACCEPTED -> ENROLLING -> ENROLLED` handovers use short transactions (`SELECT ... FOR UPDATE` and `pg_advisory_xact_lock`, never `pg_advisory_lock`) and never hold database locks across outbound HTTP calls.
- Registration fees and payment amounts are integer Rupiah (`BIGINT` / `i64`); late-document deadlines (`limitDate`, `overdueAfter`) and active wave dates are evaluated in `Asia/Jakarta`.
- All protected endpoints enforce 39 explicit `admissions.*` / `admission-*.*` permissions, internal endpoints enforce `ProvisioningToken` (`x-provisioning-token`), and admin mutations record post-commit audit logs via `service_kit::audit_log::audit`.
- The default texts of the front page stand only in `src/modules/landing/defaults.json`. `GET /admissions/landing` answers with the published section, or with the default when none was published or the stored one is unreadable, and names those sections in `defaultSections`. `admission-web` and `portal-service` read them from there. The draft answer carries all of them in `defaults`.
- Router is tiered explicitly: standard JSON/streaming (`1 MiB`, 15s), multipart uploads (`6 MiB`, 30s), and bulk/fan-out routes (`1 MiB`, `BULK_REQUEST_TIMEOUT` default 60s).

## Good to know

- `STUDENT_SERVICE_URL` is optional: the service boots normally when blank, and enrollment/NIS-sync routes return `503 Service Unavailable` until configured.
