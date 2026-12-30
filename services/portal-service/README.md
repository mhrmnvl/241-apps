# portal-service

## Purpose

Owns the public website backend, CMS editorial workflows, media authorization, live school profile snapshot aggregation, and crawler metadata endpoints for MTs Persis 241 Al-Ikhlash: files upload/library, authorized public/profile media access, post categories and tags, news/articles/announcements with slug history and scheduling, gallery albums and photos, agenda entries, static pages with navigation ordering, draft/published school profile with live snapshots, homepage section configuration, unified public search, page meta resolution, JSON/XML sitemaps, `robots.txt`, and the small page with title and picture that a link preview reads.

## Depends on

- Workspace crate: `service-kit`.
- PostgreSQL 16 (its own `portal` database).
- Other services over HTTP (`x-provisioning-token`): required `identity-service` (`IDENTITY_SERVICE_URL`) for token introspection, audit logs, author profile lookup, and unit profile; optional `academic-service` (`ACADEMIC_SERVICE_URL`), `employee-service` (`EMPLOYEE_SERVICE_URL`), and `student-service` (`STUDENT_SERVICE_URL`) for live school profile snapshots (degrading missing/failing slices cleanly to `null` with 5-minute TTL caching and 1-hour stale-if-error fallback).
- Crate `persis-times`: prayer times, Hijri calendar (MABIMS) and qibla of Persis (Persatuan Islam). It keeps large tables in the binary and needs CPU time, so it runs in `spawn_blocking`.
- S3-compatible object storage (`service_kit::storage::HttpS3Storage`) plus pure-Rust SigV4 presigned GET URLs (`S3_PUBLIC_ENDPOINT`, `S3_SIGNED_URL_TTL`).

## Rules of this service

- Public visibility is always derived at read time (`deleted_at IS NULL AND status IN ('SCHEDULED','PUBLISHED') AND published_at IS NOT NULL AND published_at <= NOW()`), and missing/unpublished items return `404` across content endpoints, `/portal/public/media/{fileId}`, search, meta, sitemap, and 301 historical slug redirects.
- HTML bodies are sanitized on write via `ammonia`, allowing single-leading-`/` relative URLs (`/portal/public/media/...`) and blocking protocol-relative `//`, scripts, and unsafe schemes.
- Persis is the source of prayer times and Hijri dates. `prayer_calendar` answers with the values of `persis-times` or refuses with `PRAYER_CALENDAR_UNAVAILABLE`; never put another formula or calendar beside it. The safety minutes and the height above sea level are constants in `prayer_calendar/domain/prayer.rs`. The height is the one of the school (670 m, Open-Meteo Elevation API, the source that Persis uses) and moves sunrise and maghrib by up to five minutes: change it when the school moves. The Hijri months are computed once a day.
- Router enforces `1 MiB` on JSON/crawler routes and `6 MiB` (`5 MiB` magic-byte-validated file payload) on `/files/upload` and `/portal/school-profile/images`.
- A single graceful-shutdown background loop runs every 60 seconds (`normalize_due_scheduled`) to promote due `SCHEDULED` posts, agendas, and albums to `PUBLISHED`.

## Good to know

- `/sitemap.xml`, `/robots.txt`, and the link preview pages (`GET /` and every other address) are intentionally excluded from `contracts/portal/openapi.json`. The gateway sends only link preview programs to those pages (`linkPreviews` in `infra/hosts.json`); visitors and search engines get `portal-web`.
