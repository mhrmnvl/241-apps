# API Contract Standard

Applies to every HTTP handler, response DTO, and emitted OpenAPI contract in `contracts/`.

## Envelopes and JSON Casing

- All JSON payloads use `camelCase` (`#[serde(rename_all = "camelCase")]`).
- All API enum values and error `code` fields use `SCREAMING_SNAKE_CASE`.
- Success responses use `{ "statusCode": 200, "message": "Success", "data": ... }`.
- Paginated responses use `{ "statusCode": 200, "message": "Success", "data": [...], "meta": { "total": 0, "page": 1, "limit": 20 } }`.
- Error responses use `{ "statusCode": 4xx, "code": "OPTIONAL_CODE", "message": "...", "data": null }`; 5xx responses return `{ "statusCode": 500, "message": "Internal server error", "error": "Internal Server Error", "data": null }`.
- Write `message` in US English. Give each refusal that a user can read its own stable `code`; the web owns the Indonesian sentence for it.

## Pagination and Sorting

- Paginated lists accept `page` (>= 1) and `limit` (1..=100).
- `sortBy` is a fixed Rust enum mapped to explicit static SQL columns, never raw user strings.
- Every sorted query ends with `id ASC` as a deterministic tie-breaker.

## OpenAPI Emission

- Code-first via `utoipa`: each service exposes `src/bin/emit_openapi.rs` which prints deterministic sorted JSON to `contracts/<service>/openapi.json` without connecting to PostgreSQL.
- `info.version` equals `CARGO_PKG_VERSION`.
- CI runs `emit-openapi --check` and fails on drift.

## Compatibility and request semantics

- Define method, path, permission, resource scope, content type, status, shape and failure semantics. Preserve documented exceptions to the JSON success envelope, including binary downloads and bodyless 204 responses. A 202 response confirms acceptance only. Document how an authorized caller learns the terminal outcome.
- For partial updates specify omitted, explicit null, zero, false and empty string separately. Verify the serialized request from the consumer and the resulting stored values. Treat timestamps, rounding, enum values, required fields, defaults and error codes as observable behavior.
- Use stable IDs for ambiguous labels. Scope IDs to the authorized user and parent resource. Reject mismatched references and ambiguous targets. Give clients a stable machine-readable reason for conflicts requiring user action. Keep private details out of errors.
- Apply one end-to-end deadline across lookups and retries. Retry only transient, safely repeatable operations with bounded attempts and delay. After uncertain write completion, reconcile by operation identity. Never use a mutating call as a status probe.
- Preserve existing service-specific pagination contracts during compatibility work. Record differences from the standard limit of 100, identify consumers and test the boundary before changing it. A successful first page never proves a list is complete. Check export, display and aggregate parity under the same scope.

## Change review

1. Compare added and removed method/path pairs, operation IDs, permissions, parameters, schemas, references and response variants. A count alone cannot detect a swapped operation. Investigate count drift before updating fixtures.
2. Identify supported callers, including service adapters, web clients, workers and older installed clients. Check old callers against the new server. During mixed deployments test the fallback when a capability is unavailable. Additive fields can affect strict parsers.
3. Regenerate the affected contracts from Rust and run `bun run api:generate`. Review generated packages and any necessary lockfile changes. Repeat generation for determinism. Run `bun run api:check`, `bun run api:typecheck`, the consumer tests and the [full gate](testing.md).
4. Release compatible readers before enabling new writes. Retire old behavior only after the support window and rollback dependencies are accounted for. Document the recovery path for incompatible persisted values.
