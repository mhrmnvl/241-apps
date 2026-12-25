# API Contract Standard

Applies to every HTTP handler, response DTO, and emitted OpenAPI contract in `contracts/`.

## Envelopes and JSON Casing

- All JSON payloads use `camelCase` (`#[serde(rename_all = "camelCase")]`).
- All API enum values and error `code` fields use `SCREAMING_SNAKE_CASE`.
- Success is `{ "statusCode": 200, "message": "Success", "data": ... }`.
- A list that can grow is paged and adds `"meta": { "page": 1, "limit": 20, "total": 0 }`. Numbers a screen needs besides the rows, such as `counts` or `summary`, also go into `meta`.
- An error is `{ "statusCode": 409, "code": "CLASS_FULL", "message": "Class full", "data": { "name": "VII-A" } }` and nothing else. `data` holds the values of the refusal, or `null`. A 5xx answer has the same four fields and never tells the cause.
- DELETE, and an action without a result, answer 204 without a body. A DELETE whose page needs what is left may return it; list it in `EXCEPTIONS` of `scripts/check-api-shape.py`.
- `meta` never holds a page count; the reader computes it from `total` and `limit`.
- A list searches with `search` and limits a period with `fromDate` and `toDate`. A date in a body or an answer states its format (`#[schema(format = Date)]`), and a request still accepts a full timestamp for it.
- Write `message` in US English. Give each refusal that a user can read its own stable `code`; the web owns the Indonesian sentence for it in `packages/web-shared/src/errors/<service>.json`, or in `platform.json` when several services raise the code. `scripts/check-error-codes.py` fails on a code without a sentence, a sentence nobody raises and a value the sentence needs but the service does not give.
- One code has one status in every service, except that 404 may stand next to it: 404 when the address names nothing, the other status when the body or the current data does. Pick the status by the cause; the same script refuses a code with two others.
  - 400: the request is wrong by itself, or its body names a record that does not exist.
  - 403: the caller may not do this.
  - 409: the request is fine, but the stored data refuse it now: a name in use, a finished loan, no active semester.
  - 413: the file or body is too large.
  - 422: the body does not fit the contract (`INVALID_BODY`), or its values break a rule between them.

## Paths and keys

- The key in a path is the UUID. The exceptions are a closed list:
  - `slug` on public portal pages, and `{year}/{month}` of a period.
  - Fixed names: `slot`, `type`, `key`, `kind`, `reportType`, `borrowerType`, `typeCode`.
  - Codes that a person or a scanner enters: class code and grade level in the student import, region code, role code, and `copyCode` of a library book. Turn such a code into an ID once, at the entrance.
- A class code repeats every academic year (`classrooms_year_code_active_key`), so it is never a key between services.
- One record is `/<resource>/{id}`. A record by its owner is `/<resource>/by-<owner>/{<owner>Id}`. Many records at once are `POST /<resource>/by-ids`. Never call once per row.

`scripts/check-api-shape.py` reads the contracts and fails on another form of a delete, search, period, date or owner path. An endpoint that must differ stands in its `EXCEPTIONS` with the reason.

## One endpoint per question

- `GET /<resource>/options` feeds a picker: ID, name, number and whether it is active, paged and searchable.
- `POST /<resource>/by-ids` and `/by-user-ids` answer a known set of records, 1 to 500 IDs; more is `400 TOO_MANY_IDS` (`platform_core::ids::check_batch`).
- `GET /<resource>/directory` returns every active record for a service that searches in fields of several services.
- Before adding an endpoint between services, extend one of these with the missing field.

## Personal data

- NIK, birth place and date, email, phone, KK number and NPWP have their own permission (`students.read-personal`, `employees.read-personal`).
- A response puts them in an object `personal`, which is `null` without the permission. A search by NIK without the permission finds nothing.
- A list never returns them outside `personal`. `scripts/check-guardrails.py` reads the contracts and knows two exceptions: the applications that admission staff check, and the birth place and date that correspondence prints in a letter.
- An endpoint between services returns only the fields its callers read.

## Pagination and Sorting

- Paginated lists accept `page` (>= 1) and `limit` (1..=100, default 20). `PaginationParams::validated()` is the only place with this rule: a value outside it is a `400 INVALID_PAGINATION`, never a silently shortened list. A service that needs every row calls `ServiceClient::get_all`, a web app calls `fetchAllPages`.
- Exceptions: `/admissions/internal/payments` takes up to 1,000 rows because the finance queue shows its own notice at 500. The pickers of library and counseling and the blocks of the public site have smaller fixed sizes.
- `sortBy` is a fixed Rust enum mapped to explicit static SQL columns, never raw user strings.
- Every sorted query ends with `id ASC` as a deterministic tie-breaker.
- One filter has one name in every service, checked by `scripts/check-guardrails.py`:

| Filter                    | Name                                                                    |
| ------------------------- | ----------------------------------------------------------------------- |
| Free text                 | `search`                                                                |
| First and last day        | `fromDate`, `toDate`, both included                                     |
| One day                   | `date`, or `asOfDate` for a balance on that day                         |
| State of a record         | `status`                                                                |
| In use or not             | `isActive`. Left out means all. A choice list in a form asks for `true` |
| A record of another table | `<table>Id`                                                             |
| Order                     | `sortBy`, `sortOrder`                                                   |

- A filter that changes which rows count runs in the query of the service, before paging. The web never filters a page it already received.

## OpenAPI Emission

- Code-first via `utoipa`: each service exposes `src/bin/emit_openapi.rs` which prints deterministic sorted JSON to `contracts/<service>/openapi.json` without connecting to PostgreSQL.
- `platform_core::openapi::document` finishes every document: version, `/health`, the shared schemas, the ways to sign in, the default that a caller must be signed in, and the error answers. A service describes only its own endpoints.
- An endpoint names an error only by its status, `(status = 409)`, and adds a `description` when the usual one is not enough. The function gives it the text and the body. It adds by itself what follows from the endpoint: 401 and 403 from the caller, 400 from parameters or a body, 413 and 422 from a body. `scripts/check-guardrails.py` refuses these when they are written by hand.
- The handler decides who may call it, and its `utoipa::path` says the same. `scripts/check-guardrails.py` fails when they differ, so an endpoint without a caller must say openly that it is public:

| Argument of the handler | In `utoipa::path`                                           |
| ----------------------- | ----------------------------------------------------------- |
| `AuthenticatedUser`     | nothing                                                     |
| `ProvisioningToken`     | `security(("provisioningToken" = []))`                      |
| `Caller`                | `security(("bearerAuth" = []), ("provisioningToken" = []))` |
| `AuthenticatedDevice`   | `security(("deviceToken" = []))`                            |
| none of these           | `security(())`                                              |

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
3. Regenerate the affected contracts from Rust and run `bun run api:generate`. Review generated packages and any necessary lockfile changes. Repeat generation for determinism. Run `bun run api:check`, `bun run api:typecheck`, the consumer tests and the [full gate](testing.md#full-gate).
4. Release compatible readers before enabling new writes. Retire old behavior only after the support window and rollback dependencies are accounted for. Document the recovery path for incompatible persisted values.
