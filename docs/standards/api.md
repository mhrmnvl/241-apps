# API Contract Standard

Applies to every HTTP handler, response DTO, and emitted OpenAPI contract in `contracts/`.

## Envelopes and JSON Casing

- All JSON payloads use `camelCase` (`#[serde(rename_all = "camelCase")]`).
- All API enum values and error `code` fields use `SCREAMING_SNAKE_CASE`.
- Success responses use `{ "statusCode": 200, "message": "Success", "data": ... }`.
- Paginated responses use `{ "statusCode": 200, "message": "Success", "data": [...], "meta": { "total": 0, "page": 1, "limit": 20 } }`.
- Error responses use `{ "statusCode": 4xx, "code": "OPTIONAL_CODE", "message": "...", "data": null }`; 5xx responses return `{ "statusCode": 500, "message": "Internal server error", "error": "Internal Server Error", "data": null }`.

## Pagination and Sorting

- Paginated lists accept `page` (>= 1) and `limit` (1..=100).
- `sortBy` is a fixed Rust enum mapped to explicit static SQL columns, never raw user strings.
- Every sorted query ends with `id ASC` as a deterministic tie-breaker.

## OpenAPI Emission

- Code-first via `utoipa`: each service exposes `src/bin/emit_openapi.rs` which prints deterministic sorted JSON to `contracts/<service>/openapi.json` without connecting to PostgreSQL.
- `info.version` equals `CARGO_PKG_VERSION`.
- CI runs `emit-openapi --check` and fails on drift.
