# portal-service

## Purpose

Owns the public website backend, CMS editorial workflows, media authorization, live school profile snapshot aggregation, and crawler metadata endpoints for MTs Persis 241 Al-Ikhlash: files upload/library, authorized public/profile media access, post categories and tags, news/articles/announcements with slug history and scheduling, gallery albums and photos, agenda entries, static pages with navigation ordering, draft/published school profile with live snapshots, homepage section configuration, unified public search, page meta resolution, JSON/XML sitemaps, `robots.txt`, and `PORTAL_DIST_PATH` SPA HTML `<meta>` injection.

Port `3600` locally; database `portal` (16 tables, idempotent reference seed for 4 post categories, 4 homepage sections, and 5 navigation items in `0001_create_portal_schema.sql`).

## Depends on

- Workspace crate: `platform-core`.
- PostgreSQL 16 (its own `portal` database).
- Other services over HTTP (`x-provisioning-token`): required `identity-service` (`IDENTITY_SERVICE_URL`) for token introspection, audit logs, author profile lookup, and unit profile; optional `academic-service` (`ACADEMIC_SERVICE_URL`), `hr-service` (`HR_SERVICE_URL`), and `student-service` (`STUDENT_SERVICE_URL`) for live school profile snapshots (degrading missing/failing slices cleanly to `null` with 5-minute TTL caching and 1-hour stale-if-error fallback).
- S3-compatible object storage (`platform_core::storage::HttpS3Storage`) plus pure-Rust SigV4 presigned GET URLs (`S3_PUBLIC_ENDPOINT`, `S3_SIGNED_URL_EXPIRY_SECONDS`).

## Rules specific to this package

- Public visibility is always derived at read time (`deleted_at IS NULL AND status IN ('SCHEDULED','PUBLISHED') AND published_at IS NOT NULL AND published_at <= NOW()`), and missing/unpublished items return `404` across content endpoints, `/portal/public/media/{fileId}`, search, meta, sitemap, and 301 historical slug redirects.
- HTML bodies are sanitized on write via `ammonia`, allowing single-leading-`/` relative URLs (`/portal/public/media/...`) and blocking protocol-relative `//`, scripts, and unsafe schemes.
- Router enforces `1 MiB` on JSON/crawler routes and `6 MiB` (`5 MiB` magic-byte-validated file payload) on `/files/upload` and `/portal/school-profile/images`.
- A single graceful-shutdown background loop runs every 60 seconds (`normalize_due_scheduled`) to promote due `SCHEDULED` posts, agendas, and albums to `PUBLISHED`.

## Gotchas

- Run `portal-service --migrate` before starting on a fresh database.
- `distroless/cc` has no shell or `curl`; container health checks run `portal-service --healthcheck`.
- Regenerate `contracts/portal/openapi.json` via `cargo run -p portal-service --bin portal-emit-openapi -- --write contracts/portal/openapi.json` after any DTO or route change.
- `/sitemap.xml`, `/robots.txt`, and the SPA HTML fallback (`GET /` / `GET /{*path}`) are intentionally excluded from `contracts/portal/openapi.json`.

## Open work

- `portal-web` migration and production VPS registration (`services.json`, `compose.yaml`, `lock.json`) are deferred until full cutover.
