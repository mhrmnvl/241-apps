# Backend Standard

Applies to `crates/platform-core` and every service under `services/`.

## Module Architecture

- **Pattern:** Modular Vertical Slice + Pragmatic DDD.
- **Encapsulation:** Each module's `mod.rs` exposes only `pub(crate) fn router()` (and explicitly shared domain value types when needed). `repo` and `use_cases` stay private inside the module so cross-module coupling fails at compile time.
- **Dependencies point one way:** `http -> use_cases -> (domain + repo)`. `domain.rs` is pure Rust with zero `axum` or `sqlx` imports.
- **One business operation per file** inside `use_cases/`.

## Where Shared Code Lives

Code that two services need belongs in `crates/platform-core`, one module per concern. Look there before writing a helper. `scripts/check-clones.py` compares blocks of eight or more equal lines between services and fails when the Rust total in `scripts/clone-baseline.json` grows. Share the new copy, or add the files to `allow` with the reason they must differ. After removing copies run `python3 scripts/check-clones.py --update`.

## Boundaries and Inter-Service Calls

- Each service owns one PostgreSQL database named after its domain and migrates it via forward-only SQL in `migrations/` (`sqlx::migrate!`).
- Services communicate only over HTTP using `x-provisioning-token` through narrow trait ports under `src/platform/` with `reqwest` (`rustls-tls`) adapters.
- Every cross-service call fails closed with `503` on network/timeout/non-2xx/schema mismatch.

## Tables

`crates/platform-core/tests/table_rules.rs` checks these rules against the migrations of every service.

- **Who:** a column that points to a person is a verb and `_by_id`: `created_by_id`, `approved_by_id`, `voided_by_id`. The API field is `createdById`. A row that only says "this person did this action" uses `actor_id` next to `action`. The table keeps the id, not the name. A name is copied only when a printed document must keep it (`assignee_name_snapshot`).
- **Name of the person:** next to `createdById` a response for staff sends `createdByName`. Declare the pairs once with `actor_names!` and wrap the body in the handler: `with_actor_names(&state, body).await`. It asks the identity service for all ids of the page in one request and keeps the names for ten minutes. A name that cannot be fetched is `null` and never fails the page. Answers for students, parents and applicants keep `null`. In the web, show the names with `ActionTrail` or `createPersonColumn` from `packages/ui`.
- **When:** every table with an `id` has `created_at` and `updated_at`, both `timestamptz NOT NULL DEFAULT now()`. The trigger `set_updated_at` moves `updated_at` with every change, so a query does not have to. A new table creates that trigger in its own migration. Rows from before 26 December 2026 got the best known moment: their own (`uploaded_at`), that of the row they belong to, or the day of the migration when nothing was known.
- **References:** every foreign key is the first column of an index, named `<table>_<column>_idx`.
- **Status:** one word per meaning in every service: `DRAFT`, `PENDING`, `IN_PROGRESS`, `SUBMITTED`, `APPROVED`, `REJECTED`, `COMPLETED`, `CANCELLED`, `VOIDED`. The word is a state, not a command, and matches its time and person columns (`VOIDED`, `voided_at`, `voided_by_id`). What follows from other data, such as overdue, is computed by the service and never stored.
- **Code:** a table gets a `code` only when people type or print it, or when a program decides by it. Every other table has `id` and `name`. A program never decides by a `name`. The code of a deleted row can be used again: `CREATE UNIQUE INDEX ... (code) WHERE deleted_at IS NULL`. Only `presence_credentials.code` stays taken, because an old card may still exist.

## Data, Time, and Money

- Soft-deletable tables filter `deleted_at IS NULL` by default.
- Store instants as UTC `TIMESTAMPTZ`; derive calendar dates (due dates, overdue days) in `SCHOOL_TIME_ZONE` (`Asia/Jakarta`) via `platform_core::time`.
- Monetary amounts use integer Rupiah (`BIGINT` / `i64`), never floating point.
- Multi-write invariants use short PostgreSQL transactions with row locks (`SELECT ... FOR UPDATE`) and database unique/partial-unique constraints. Never hold a DB transaction open across HTTP calls.
- Post-commit audit logging uses `platform_core::audit_log::safe_write_audit` so an audit outage logs an error without falsely failing an already-committed mutation.
- Every service wraps its router in `platform_core::change_log::with_change_log`. Each successful change by a signed-in user becomes one row in the central audit log: who, which action, which record and when. Add what the address does not say with `add_change_detail`, never a password, a personal value or the whole body. A handler that writes its own entry with `safe_write_audit` replaces the general one. Only addresses with constant traffic from students during an exam use `skip_change_log`. A `POST` that only reads ends in a word of `READ_ENDINGS`.

## VPS and Runtime Budget

- Default `TOKIO_WORKER_THREADS=1` (configurable via env).
- DB pool defaults: `min_connections = 0`, `max_connections = 5`, `idle_timeout = 60s`, `acquire_timeout = 5s`.
- No `features = ["full"]` on Cargo dependencies; use `rustls` only.
- Production files stay `<= 200` non-empty lines (`scripts/check-guardrails.py`), functions `<= 50` lines (`clippy::too_many_lines`), zero comments in `.rs` files.

## Read paths and SQL

- Determine which fields affect visibility, inclusion, order and totals before paging. Apply those decisions to the complete eligible set. Fetch display-only details for the returned page. Reassemble by stable identity and preserve the original ordering.
- Join locally owned tables with explicit projections. Use an existence check or distinct keys for membership. Keep full snapshots for consumers that require their contents. Avoid fetching or deserializing blobs merely to check presence.
- For remote attributes, batch distinct keys with bounded fan-out. Distinguish a successful missing record from a failed dependency. An optional display fallback must be explicit in the endpoint contract and cannot grant access or change totals. Verify completeness at the upstream page limit and one row beyond.
- Prefer one local query for a single consumer. A view can share repeated local definitions. Compare plans and row counts before introducing a stored projection. Require a freshness limit, update and delete handling, authorization, rebuild, reconciliation and a recovery owner. Keep authoritative writes in the original service.
- Compare representative plans before adding indexes. Record selectivity, buffers, actual versus estimated rows, sort costs, write amplification and migration lock exposure. Include skew, soft deletes and empty selections. A sequential scan of a tiny relation can be appropriate.

## Concurrent writes and replay

1. State the protected business key and every writer, including imports, retries, scheduled work and administrative actions. Resolve external inputs before taking local locks. If remote facts can change before commit, define version validation or reconciliation.
2. Acquire affected keys in deterministic order. Protect the first insert through a unique constraint or an existing stable parent lock. Recheck existence, scope, version, state transitions and limits under the same transaction as the write. An earlier eligibility query alone is insufficient.
3. For corrections, preserve unchanged fields, original values and attribution. Compare incoming and stored revisions at storage precision. A duplicate with identical content has one effect. A reused identity with conflicting content needs an explicit conflict outcome. Reject or ignore stale changes according to the contract.
4. Freeze derived totals, source references and publication state from the same consistent input. Verify that single and bulk paths use equivalent policies. A failed local step must leave no partial state. Preserve post-commit audit behavior.
5. For durable external work use the existing outbox when available. A process-local lock cannot coordinate multiple replicas. Follow [operations](operations.md) for acceptance, recovery and ambiguous external writes.

## Resource ownership

Bound task count, buffered rows, bytes and lifetime before scheduling work. Move blocking or CPU-heavy parsing away from the single async worker and cap concurrent jobs. Release pool connections before waiting on remote I/O. Account for simultaneous queries within one request. Test cancellation while queued, while holding a lock and after commit.

For shared cache loads, key by visibility and all selection inputs. Bound key count and entry size. Coalesce identical in-flight reads where measured. Invalidation must beat a delayed loader. On error or cancellation, release waiters and allow the next request to recover. Apply the [performance checks](performance.md) before increasing timeouts or pools.
