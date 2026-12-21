# AGENTS.md: assessment-service

Read [README.md](README.md) first, then the root [AGENTS.md](../../AGENTS.md).

## Standards that apply

- [backend](../../docs/standards/backend.md)
- [api](../../docs/standards/api.md)
- [security](../../docs/standards/security.md)
- [testing](../../docs/standards/testing.md)
- For score writes, publication, classroom locks, RDM or contract changes, check the [assessment review and regression cases](../../docs/standards/assessment.md) against the current implementation.

## Working here

- Zero comments in `.rs` files; `<= 200` non-empty production lines per `.rs` file.
- Every `repo/` query and command must have a `#[sqlx::test]` against PostgreSQL 16.
- Run `bash scripts/gate.sh` from workspace root before claiming completion.
