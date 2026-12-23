# Contributing

## Workflow

1. Follow `AGENTS.md` and `docs/standards/*`.
2. Write failing tests first (TDD), then implement minimal clean code.
3. Run focused checks, then open a pull request to `dev`. The [full gate](docs/standards/testing.md#full-gate) must pass there.
4. Use Conventional Commits (`feat(library): ...`, `fix(platform-core): ...`) with no AI attribution or `Co-Authored-By` lines.
5. Do not edit `contracts/*/openapi.json` by hand; regenerate via `emit-openapi`.
6. Work happens in `mhrmnvl/241-apps` on `dev`. A release is a commit of `dev` that is pushed to `main` of `mts241alikhlash/241-apps` and deployed there by the owner. See [deploy](docs/guides/deploy.md).
