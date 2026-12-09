# Backend Standard

Applies to `crates/platform-core` and every service under `services/`.

## Module Architecture

- **Pattern:** Modular Vertical Slice + Pragmatic DDD.
- **Encapsulation:** Each module's `mod.rs` exposes only `pub(crate) fn router()` (and explicitly shared domain value types when needed). `repo` and `use_cases` stay private inside the module so cross-module coupling fails at compile time.
- **Dependencies point one way:** `http -> use_cases -> (domain + repo)`. `domain.rs` is pure Rust with zero `axum` or `sqlx` imports.
- **One business operation per file** inside `use_cases/`.

## Boundaries and Inter-Service Calls

- Each service owns one PostgreSQL database named after its domain and migrates it via forward-only SQL in `migrations/` (`sqlx::migrate!`).
- Services communicate only over HTTP using `x-provisioning-token` through narrow trait ports under `src/platform/` with `reqwest` (`rustls-tls`) adapters.
- Every cross-service call fails closed with `503` on network/timeout/non-2xx/schema mismatch.

## Data, Time, and Money

- Soft-deletable tables filter `deleted_at IS NULL` by default.
- Store instants as UTC `TIMESTAMPTZ`; derive calendar dates (due dates, overdue days) in `SCHOOL_TIME_ZONE` (`Asia/Jakarta`) via `platform_core::time`.
- Monetary amounts use integer Rupiah (`BIGINT` / `i64`), never floating point.
- Multi-write invariants use short PostgreSQL transactions with row locks (`SELECT ... FOR UPDATE`) and database unique/partial-unique constraints. Never hold a DB transaction open across HTTP calls.
- Post-commit audit logging uses `platform_core::audit_log::safe_write_audit` so an audit outage logs an error without falsely failing an already-committed mutation.

## VPS and Runtime Budget

- Default `TOKIO_WORKER_THREADS=1` (configurable via env).
- DB pool defaults: `min_connections = 0`, `max_connections = 5`, `idle_timeout = 60s`, `acquire_timeout = 5s`.
- No `features = ["full"]` on Cargo dependencies; use `rustls` only.
- Production files stay `<= 200` non-empty lines (`scripts/check-guardrails.py`), functions `<= 50` lines (`clippy::too_many_lines`), zero comments in `.rs` files.
