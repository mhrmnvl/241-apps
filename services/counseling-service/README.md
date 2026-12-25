# counseling-service

## Purpose

Owns the student guidance and student affairs (BK & Kesantrian) domain for MTs Persis 241 Al-Ikhlash: code of conduct rules, violation and tardiness incidents, confidential counseling cases and sessions, structured internal letters with immutable calendar-year numbering and signed scan archiving, daily gate/exit passes, student affairs activities and document archives, 360° student guidance profiles, and dashboard summaries.

## Depends on

- Workspace crate: `platform-core` (including `platform_core::storage` for SigV4 S3/MinIO uploads and streaming downloads).
- Other services over HTTP (`x-provisioning-token`, narrow read models under `src/clients/`): `identity-service`, `student-service`, `employee-service`, `academic-service`.
- PostgreSQL 16 (its own `counseling` database) and S3-compatible object storage (MinIO locally).

## Rules of this service

- Confidential counseling session notes require `counseling-sessions.read-sensitive` (or `counseling-sessions.manage` for writes); non-sensitive case/profile endpoints must never leak session notes.
- All `counseling-*` permissions are `EXPLICIT_ONLY` in `identity-service`.
- Issued letters freeze letterhead and signer snapshots and retain immutable sequential numbers even when voided; S3 objects referenced by active records are protected from premature deletion.
- Binary attachments are streamed through `GET /counseling-attachments/{id}/content` with cross-module permission enforcement instead of exposing raw S3 URLs.
