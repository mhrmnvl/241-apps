# Backend Standard

Applies to `crates/service-kit` and every service under `services/`.

## Module Architecture

- **Pattern:** Modular Vertical Slice + Pragmatic DDD.
- **Encapsulation:** Each module's `mod.rs` exposes only `pub(crate) fn router()` (and explicitly shared domain value types when needed). `repo` and `use_cases` stay private inside the module so cross-module coupling fails at compile time.
- **Dependencies point one way:** `http -> use_cases -> (domain + repo)`. A layer never uses one above it, and `scripts/check-guardrails.py` refuses it:

  | Layer       | Never uses                                             |
  | ----------- | ------------------------------------------------------ |
  | `domain`    | `axum`, `sqlx`, `reqwest`, `repo`, `use_cases`, `http` |
  | `repo`      | `axum`, `reqwest`, `use_cases`, `http`                 |
  | `use_cases` | `axum`, a query of `sqlx`, `http`                      |
  | `http`      | a query of `sqlx`                                      |

  Types that several layers share stand in `dto.rs` beside `domain.rs`, not under `http/`. A handler may call one read of `repo` when there is nothing to decide. An enum that a column stores as text gets `stored_as_text!(Name)` in `repo`; its `serde` names are the stored names.

- **One business operation per file** inside `use_cases/`.

### Layout of a service

```
src/main.rs  lib.rs  app.rs  state.rs
src/config.rs  openapi.rs      a folder once the file passes 200 lines
src/modules/<module>/          mod.rs  domain  dto  repo  use_cases  http
src/clients/                   ports and adapters for other services
src/shared/                    code that several modules of this service use
```

A part that only one service has keeps a descriptive name: `seeds/` in academic, `jobs/` in exam, `catalog/` in identity.

A module that owns one resource has its plural name (`students`, `payslips`). A module that groups several resources of one area has the singular name of the area (`payroll`, `ledger`, `leave`, `homeroom`). A thing that exists once is singular (`school_profile`).

### Names

| What              | Name                                                                     |
| ----------------- | ------------------------------------------------------------------------ |
| Request body      | `<Action><Resource>Request`; an upload with several parts ends in `Form` |
| Response          | `<Resource>Dto`                                                          |
| Query parameters  | `<Resource>Query`                                                        |
| Database row      | `<Resource>Row`                                                          |
| File or folder    | `dto`, never `dtos`                                                      |
| Handler           | starts with `handle_`; `operation_id` holds the name in the contract     |
| Use case file     | the action, such as `create.rs`                                          |
| Integration test  | `tests/<subject>_tests.rs`                                               |
| SQL time function | `now()`                                                                  |

`scripts/check-guardrails.py` checks the file names, the handlers and the names of request bodies. Older request bodies stand in `scripts/request-names.json`; take a name out of that list when you rename it, and add none.

A function, type or constant has the narrowest visibility that compiles. A module in `lib.rs`, `modules/mod.rs`, `clients/mod.rs` or `shared/mod.rs` is `pub` only when a test or a binary uses it. The lint `unreachable_pub` fails on a `pub` that nothing outside can reach, and narrow items let the compiler find unused code.

## Where Shared Code Lives

Code that two services need belongs in a crate, one module per concern. Look here before writing a helper, and put a new infrastructure helper in the crate, not in the service.

| Need                                                      | Module                                                                      |
| --------------------------------------------------------- | --------------------------------------------------------------------------- |
| Configuration, database pool, start and stop of a service | `service_kit::config`, `db`, `service`, `health`                            |
| Router layers, time limit, body size, logs                | `service_kit::middleware`                                                   |
| Success and error answers, reading a refusal              | `service_kit::response`, `error`                                            |
| Who is calling and what they may do                       | `service_kit::auth`, `identity`, `caller`, `access_control`, `provisioning` |
| Pages, search text, sort order                            | `service_kit::pagination`, `sql`, `text`                                    |
| Fields a PATCH may leave out or empty                     | `service_kit::patch`                                                        |
| Lists of IDs: repeats and the limit of a batch            | `service_kit::ids`                                                          |
| Values kept in memory for a while                         | `service_kit::cache`                                                        |
| Names and photos of people                                | `service_kit::profiles`                                                     |
| Uploads, file checks and object storage                   | `service_kit::multipart`, `storage`                                         |
| Passwords and secrets                                     | `service_kit::password`, `password_policy`, `secrets`                       |
| Dates and Excel dates                                     | `service_kit::time`                                                         |
| HTML written by users                                     | `service_kit::html`                                                         |
| Audit log                                                 | `service_kit::audit_log`                                                    |
| Emitting the OpenAPI contract                             | `service_kit::openapi`                                                      |
| Data of another service                                   | [`service-clients`](../../crates/service-clients/README.md)                 |

Business rules stay in their service, also when two services have a similar one.

`scripts/check-clones.py` compares blocks of eight or more equal lines between services and fails when the Rust total in `scripts/clone-baseline.json` grows. Share the new copy, or add the files to `allow` with the reason they must differ. After removing copies run `python3 scripts/check-clones.py --update`.

## Boundaries and Inter-Service Calls

- Each service owns one PostgreSQL database named after its domain and migrates it via forward-only SQL in `migrations/` (`sqlx::migrate!`).
- Services communicate only over HTTP with `x-provisioning-token`, through the clients of [`service-clients`](../../crates/service-clients/README.md). Its README holds the limits, the caching and the time limits. A service may keep a narrow port trait under `src/clients/` for its tests; the adapter only maps. `scripts/check-guardrails.py` fails when a service calls `ServiceClient` itself.
- When the data decides something (exists, belongs to, amount, permission), a failed call fails the request with `503`. When it only decorates a list, such as a name or a class code, the row shows `-` and the log gets a warning.
- Data that a write depends on is read fresh. Scores, money, permissions, counts used as guards and existence checks are never cached.
- Services do not call each other in a circle, and identity calls no service. `scripts/check-service-graph.py` reads the calls from the source and prints the circle. It knows two edges that stay for now, academic to student and student to assessment, and counts what employee needs from academic and presence as payroll. Do not add an edge to that list; pass the value in the request or move the question to the service that owns the answer.

## Tables

`crates/service-kit/tests/table_rules_tests.rs` checks these rules against the migrations of every service.

- **Who:** a column that points to a person is a verb and `_by_id`: `created_by_id`, `approved_by_id`, `voided_by_id`. The API field is `createdById`. A row that only says "this person did this action" uses `actor_id` next to `action`. The table keeps the id, not the name. A name is copied only when a printed document must keep it (`assignee_name_snapshot`).
- **Name of the person:** next to `createdById` a response for staff sends `createdByName`. Declare the pairs once with `actor_names!` and wrap the body in the handler: `with_actor_names(&state, body).await`. It asks the identity service for all ids of the page in one request and keeps the names for ten minutes. A name that cannot be fetched is `null` and never fails the page. Answers for students, parents and applicants keep `null`. In the web, show the names with `ActionTrail` or `createPersonColumn` from `packages/ui`.
- **When:** every table with an `id` has `created_at` and `updated_at`, both `timestamptz NOT NULL DEFAULT now()`. The trigger `set_updated_at` moves `updated_at` with every change, so a query does not have to. A new table creates that trigger in its own migration. Rows from before 26 December 2026 got the best known moment: their own (`uploaded_at`), that of the row they belong to, or the day of the migration when nothing was known.
- **References:** every foreign key is the first column of an index, named `<table>_<column>_idx`.
- **Status:** one word per meaning in every service: `DRAFT`, `PENDING`, `IN_PROGRESS`, `SUBMITTED`, `APPROVED`, `REJECTED`, `COMPLETED`, `CANCELLED`, `VOIDED`. The word is a state, not a command, and matches its time and person columns (`VOIDED`, `voided_at`, `voided_by_id`). What follows from other data, such as overdue, is computed by the service and never stored.
- **Code:** a table gets a `code` only when people type or print it, or when a program decides by it. Every other table has `id` and `name`. A program never decides by a `name`. The code of a deleted row can be used again: `CREATE UNIQUE INDEX ... (code) WHERE deleted_at IS NULL`. Only `presence_credentials.code` stays taken, because an old card may still exist.

## Data, Time, and Money

- Soft-deletable tables filter `deleted_at IS NULL` by default.
- Store instants as UTC `TIMESTAMPTZ`; derive calendar dates (due dates, overdue days) in `SCHOOL_TIME_ZONE` (`Asia/Jakarta`) via `service_kit::time`.
- Monetary amounts use integer Rupiah (`BIGINT` / `i64`), never floating point.
- Multi-write invariants use short PostgreSQL transactions with row locks (`SELECT ... FOR UPDATE`) and database unique/partial-unique constraints. Never hold a DB transaction open across HTTP or object storage calls.
- Advisory locks belong to a transaction (`pg_advisory_xact_lock`, `pg_try_advisory_xact_lock`), never to a session. Take several of them in a fixed order.
- Write the audit record with `service_kit::audit_log::audit` after the commit. An outage of the audit service is logged and never fails a saved change. The action is `<permission resource>.<verb>`, such as `counseling-cases.delete`; `check-permissions.py` checks it. Metadata holds IDs, counts and the names of changed fields (`PatchBody`), never values such as grades, NIK or notes.

## Settings

- A duration in an env file is a whole number with its unit: `500ms`, `60s`, `15m`, `24h`, `7d`. Read it with `EnvReader::duration`; a value without a unit stops the service at the start.
- Its name ends in `_TTL`, `_TIMEOUT`, `_INTERVAL` or `_WINDOW` and never holds the unit. `check-guardrails.py` checks this.
- `EnvReader::upstream_timeout`, `bulk_request_timeout` and `signed_url_ttl` hold the defaults and limits that services share.
- Every service wraps its router in `service_kit::change_log::with_change_log`. Each successful change by a signed-in user becomes one row in the central audit log: who, which action, which record and when. A handler that has more to say (who received a role, which fields changed) writes its own entry with `service_kit::audit_log::audit`, which replaces the general one: never a password, a personal value or the whole body. Only addresses with constant traffic from students during an exam use `skip_change_log`. A `POST` that only reads ends in a word of `READ_ENDINGS`.

## VPS and Runtime Budget

- Default `TOKIO_WORKER_THREADS=1` (configurable via env).
- DB pool defaults: `min_connections = 0`, `max_connections = 5`, `idle_timeout = 60s`, `acquire_timeout = 5s`.
- `create_pool` serves requests: Postgres stops a statement after 60 seconds. Migrations, seeds and other commands use `create_command_pool`, which has no limit.
- No `features = ["full"]` on Cargo dependencies; use `rustls` only.
- Production files stay `<= 200` non-empty lines (`scripts/check-guardrails.py`), functions `<= 50` lines (`clippy::too_many_lines`), zero comments in `.rs` files.

## Read paths and SQL

- Determine which fields affect visibility, inclusion, order and totals before paging. Apply those decisions to the complete eligible set. Fetch display-only details for the returned page. Reassemble by stable identity and preserve the original ordering.
- Join locally owned tables with explicit projections. Use an existence check or distinct keys for membership. Keep full snapshots for consumers that require their contents. Avoid fetching or deserializing blobs merely to check presence.
- For remote attributes, batch distinct keys with bounded fan-out. Distinguish a successful missing record from a failed dependency. An optional display fallback must be explicit in the endpoint contract and cannot grant access or change totals. Verify completeness at the upstream page limit and one row beyond.
- Never call another service inside a loop over rows, classes or accounts. Collect the distinct keys first, then send them in one call of the shared client, which splits long lists. When the provider has no batch endpoint for the lookup, add one there and test the number of requests.
- A call that creates a record in another service sends the identifier it wants. Repeating the same call then returns the first record, so one retry after a timeout cannot leave a second one behind.
- Build a page in one of two ways. When every sorted and searched field is in the own database, count and page in SQL. When a name from another service decides order or search, read the matching rows, add the names, filter and sort, then cut the page with `NormalizedPagination::slice`. Never cut a page before a filter, and never correct a total from the rows of one page.
- Prefer one local query for a single consumer. A view can share repeated local definitions. Compare plans and row counts before introducing a stored projection. Require a freshness limit, update and delete handling, authorization, rebuild, reconciliation and a recovery owner. Keep authoritative writes in the original service.
- Compare representative plans before adding indexes. Record selectivity, buffers, actual versus estimated rows, sort costs, write amplification and migration lock exposure. Include skew, soft deletes and empty selections. A sequential scan of a tiny relation can be appropriate.

## One write path

- An action that stores data has one function, whoever starts it: a form, a list of rows, an import, a background job or another service. A single request is a batch of one.
- One module writes a table. `scripts/check-guardrails.py` finds every `INSERT INTO` and `UPDATE` and fails when a second module writes the same table. When that module must write inside its own transaction, first look for a function of the owner that accepts the transaction. Otherwise add the module to `scripts/table-writers.json` with the reason.
- An endpoint that no app and no service calls is deleted together with its permission.

## Concurrent writes and replay

1. State the protected business key and every writer, including imports, retries, scheduled work and administrative actions. Resolve external inputs before taking local locks. If remote facts can change before commit, define version validation or reconciliation.
2. Acquire affected keys in deterministic order. Protect the first insert through a unique constraint or an existing stable parent lock. Recheck existence, scope, version, state transitions and limits under the same transaction as the write. An earlier eligibility query alone is insufficient.
3. For corrections, preserve unchanged fields, original values and attribution. Compare incoming and stored revisions at storage precision. A duplicate with identical content has one effect. A reused identity with conflicting content needs an explicit conflict outcome. Reject or ignore stale changes according to the contract.
4. Freeze derived totals, source references and publication state from the same consistent input. Verify that single and bulk paths use equivalent policies. A failed local step must leave no partial state. Preserve post-commit audit behavior.
5. For durable external work use the existing outbox when available. A process-local lock cannot coordinate multiple replicas. Follow [operations](operations.md) for acceptance, recovery and ambiguous external writes.

## Resource ownership

Bound task count, buffered rows, bytes and lifetime before scheduling work. Move blocking or CPU-heavy parsing away from the single async worker and cap concurrent jobs. Release pool connections before waiting on remote I/O. Account for simultaneous queries within one request. Test cancellation while queued, while holding a lock and after commit.

For shared cache loads, key by visibility and all selection inputs. Bound key count and entry size. Coalesce identical in-flight reads where measured. Invalidation must beat a delayed loader. On error or cancellation, release waiters and allow the next request to recover. Apply the [performance checks](performance.md) before increasing timeouts or pools.
