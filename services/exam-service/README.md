# exam-service

## Purpose

Owns online CBT and offline exam operations for MTs Persis 241 Al-Ikhlash: exam question media files (`S3`), Safe Exam Browser (`.seb`) configuration and request-hash verification, question bank and exam packages (with post-exam answer-key adjustment and automatic rescoring), pure-Rust `.xlsx`/`.docx` question imports, exam activities with policy presets and 7-check WIB readiness, regular and makeup exam schedules with rotating HMAC access codes, exam events/rooms/simulated-annealing seat planner/supervisors/print-pack/credential-reset/participant-numbers, live room monitor and Berita Acara / attendance scan management, student CBT sessions (supporting Web, SEB, and Istiqra 0.2.10 offline sync), essay grading, offline `.xlsx`/`.csv` score sheets, and outbox score publication to `assessment-service` (105 paths / 126 operations).

Port `4100` locally; database `exam` (27 tables, idempotent baseline seeds for 4 `exam_policy_presets` in `0001_create_exam_schema.sql`).

## Depends on

- Workspace crate: `platform-core`.
- Other services over HTTP (`x-provisioning-token`, fail-closed 503): `identity-service` (`/auth/introspect`, `/profiles/batch`, `/accounts/lookup`, `/accounts/passwords/reset`, `/audit-logs`), `academic-service`, `hr-service`, `student-service` (including participant numbers), and `assessment-service` (`POST /exam-scores`).
- S3-compatible object storage (`platform_core::storage::HttpS3Storage`, path-style) for question images, Berita Acara scans, and attendance sheet scans.
- PostgreSQL 16 (its own `exam` database).

## Rules specific to this package

- Pure-Rust document processing runs inside `tokio::task::spawn_blocking`: `.xlsx` via `calamine` + `rust_xlsxwriter` behind shared `shared::xlsx_guard` (ZIP decompression, relationship allowlist, XML sanitization, and `excel_parse_semaphore`), `.docx` via `zip` + `quick-xml` (table v2, vertical layout, `<w:numPr>` auto-numbering, and SHA-256 deduplicated `word/media/*` image uploads), and `.seb` double-gzip via `flate2` (`zlib-rs`).
- Explicit per-sub-router body limits and timeouts (`src/app.rs`): `64 KiB` (`15s`) for `/health` and public `.seb` download, `1 MiB` (`15s`) for standard JSON routes, `2 MiB` (`BULK_REQUEST_TIMEOUT_SECS`) for sync/bulk routes and 1 MiB uploads (`.seb` upload, offline score import), `3 MiB` (`BULK_REQUEST_TIMEOUT_SECS`) for 2 MiB question image uploads, and `11 MiB` (`BULK_REQUEST_TIMEOUT_SECS`) for 10 MiB uploads (question import, Berita Acara scans, attendance scans). Non-JSON `413` rejections map to `ErrorEnvelope` JSON with legacy Indonesian messages while preserving CORS headers.
- Istiqra 0.2.10 vs SEB deadline compatibility: `SEB` standalone answer saves fail with `409 TIME_UP` at `now >= deadline`, while `ISTIQRA` saves succeed up to `finalizeAt` (`deadline + 10m`) marked `receivedAfterDeadline = true`; `POST /student-exams/{sessionId}/submit` accepts `pendingAnswers` for both clients until `finalizeAt`. `POST /student-exams/{sessionId}/resume` reads `deviceId` from the JSON body rather than `X-Device-Id`.
- Four in-process 60s background loops (`activity_lifecycle`, `finalize_due_sessions`, `publish_scores`, `publish_offline_scores`, toggled by `ENABLE_BACKGROUND_JOBS`) use `AtomicBool` single-flight guards, graceful `watch` shutdown, short DB-only transactions, and `graded_at`/`entered_at` monotonic CAS for outbox publication. All PostgreSQL advisory locks are strictly transaction-scoped (`pg_advisory_xact_lock` only — never session locks) and no DB transaction spans HTTP or S3 calls.
- Dual auditing: local `exam_activity_audit_logs` and `exam_session_audit_logs` tables are written transactionally, while sensitive admin mutations also mirror best-effort post-commit via `platform_core::audit_log::safe_write_audit` (`user_id: None` for `SYSTEM_ACTOR_ID`). `POST /exam-events/{id}/credentials/reset` emits `Cache-Control: no-store`, chunks `25` users/call, and never persists or logs plaintext passwords.
- Zero role-name branching or role literals in `.rs` files; authorization flows exclusively through `platform_core::access_control::{assert_permissions, assert_any_permission}` and scoped resource guards.

## Gotchas

- Run `exam-service --migrate` before starting on a fresh database.
- `distroless/cc` has no shell or `curl`; container health checks run `exam-service --healthcheck`.
- `EXAM_ACCESS_CODE_SECRET` must be at least 32 characters and `FRONTEND_URL` must list one or more valid `http(s)` origins (used for both CORS and `SebVerifier` origin checks).
- Regenerate `contracts/exam/openapi.json` via `cargo run -p exam-service --bin exam-emit-openapi -- --write` and `packages/exam-api` via `bun run api:generate` after any DTO or route change.

## Open work

- `exam-web` frontend migration and production VPS registration (`infra/services.json`, `compose.yaml`, `lock.json`) are deferred until cutover.
