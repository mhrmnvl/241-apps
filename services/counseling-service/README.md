# counseling-service

## Purpose

Owns the student guidance and student affairs (BK & Kesantrian) domain for MTs Persis 241 Al-Ikhlash: code of conduct rules, violation and tardiness incidents, confidential counseling cases and sessions, structured internal letters with immutable calendar-year numbering and signed scan archiving, daily gate/exit passes, student affairs activities and document archives, 360° student guidance profiles, and dashboard summaries.

Port 4500 locally; database `counseling` (16 tables: `counseling_attachments`, `counseling_sequence_counters`, `ethics_rules`, `student_incidents`, `incident_evidences`, `counseling_cases`, `counseling_case_incidents`, `counseling_sessions`, `counseling_letter_settings`, `counseling_signers`, `student_activities`, `activity_documents`, `counseling_letters`, `counseling_letter_subjects`, `counseling_letter_attachments`, `student_gate_passes`).

## Depends on

- Workspace crate: `platform-core` (including `platform_core::storage` for SigV4 S3/MinIO uploads and streaming downloads).
- Other services over HTTP (`x-provisioning-token`, narrow read models under `src/platform/`): `identity-service`, `student-service`, `hr-service`, `academic-service`.
- PostgreSQL 16 (its own `counseling` database) and S3-compatible object storage (MinIO locally).

## Rules specific to this package

- Confidential counseling session notes require `counseling-sessions.read-sensitive` (or `counseling-sessions.manage` for writes); non-sensitive case/profile endpoints must never leak session notes.
- All `counseling-*` permissions are `EXPLICIT_ONLY` in `identity-service`; zero role-name branching anywhere in this crate.
- Issued letters freeze letterhead and signer snapshots and retain immutable sequential numbers even when voided; S3 objects referenced by active records are protected from premature deletion.
- Binary attachments are streamed through `GET /counseling-attachments/{id}/content` with cross-module permission enforcement instead of exposing raw S3 URLs.

## Gotchas

- Run `cargo run -p counseling-service --bin counseling-service -- --migrate` before starting the server on a fresh database.
- `distroless/cc` has no shell or `curl`; container health checks run `counseling-service --healthcheck`.
- Regenerate `contracts/counseling/openapi.json` via `cargo run -p counseling-service --bin counseling-emit-openapi -- --write contracts/counseling/openapi.json` after any DTO or route change.

## Open work

- Production VPS registration (`infra/upstreams/services.json`, `compose.yaml`, `lock.json`) is deferred to the staged deployment phase.
