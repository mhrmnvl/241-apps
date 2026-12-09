# Add a Service

1. Create `services/<name>-service/` inheriting workspace metadata and lints (`version.workspace`, `edition.workspace`, `[lints] workspace = true`).
2. Add the member to root `Cargo.toml` and `release-plz.toml`.
3. Follow `docs/standards/backend.md`: Modular Vertical Slice (`modules/<domain>/{mod,domain,repo,use_cases,http}`), narrow lookup ports under `src/platform/`, forward-only SQL in `migrations/`.
4. Expose `--migrate` and `--healthcheck` flags in `src/main.rs` and `src/bin/emit_openapi.rs` writing `contracts/<name>/openapi.json`.
5. Add a multi-stage `Dockerfile` using `cargo-chef` and `gcr.io/distroless/cc-debian12`.
6. Write unit tests, `#[sqlx::test]` repository tests, and full-router `wiremock` E2E tests.
7. Verify `bash scripts/gate.sh` passes with zero warnings and zero guardrail violations.
