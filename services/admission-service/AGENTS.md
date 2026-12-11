# AGENTS.md: admission-service

Read [README.md](README.md) first, then the root [AGENTS.md](../../AGENTS.md).

## Standards that apply

- [backend](../../docs/standards/backend.md)
- [api](../../docs/standards/api.md)
- [security](../../docs/standards/security.md)
- [testing](../../docs/standards/testing.md)

## Working here

- Zero comments in `.rs` files; `<= 200` non-empty production lines per `.rs` file.
- Every `repo/` query and command must have a `#[sqlx::test]` against PostgreSQL 16.
- Use `SELECT ... FOR UPDATE` and `pg_advisory_xact_lock` only (never session locks or transactions spanning HTTP calls).
- Run `bash scripts/gate.sh` from workspace root before claiming completion.
