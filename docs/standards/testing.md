# Testing Standard

- Follow TDD: write a failing test, verify it fails for the expected reason, write minimal code to pass, verify green, then refactor.
- **Pure domain rules (`domain.rs`):** fast unit tests with zero DB and zero mocks, including `Asia/Jakarta` UTC-midnight boundaries.
- **Repository functions (`repo/*.rs`):** every SQL query and command must have a `#[sqlx::test]` running against PostgreSQL 16 with full migrations applied, including concurrency race tests (`SELECT ... FOR UPDATE`) and pagination tie-breaker tests.
- **HTTP & platform adapters:** full Axum `Router` tests via `tower::ServiceExt::oneshot` + `wiremock` for `identity-service`, `student-service`, `hr-service`, and `academic-service`.
- **Gate:** `bash scripts/gate.sh` runs `fmt`, `clippy -D warnings`, guardrail tests and workspace check, all Rust tests, `emit-openapi --check`, `cargo-deny`, and `cargo-machete`.
