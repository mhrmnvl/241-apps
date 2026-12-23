# Contributing

## Workflow

1. Follow `AGENTS.md` and `docs/standards/*`.
2. Write failing tests first (TDD), then implement minimal clean code.
3. Run focused checks, then open a pull request to `dev`. The [full gate](docs/standards/testing.md#full-gate) must pass there.
4. Use Conventional Commits (`feat(library): ...`, `fix(platform-core): ...`) with no AI attribution or `Co-Authored-By` lines.
5. Do not edit `contracts/*/openapi.json` by hand; regenerate via `emit-openapi`.
6. A release is a commit on `main` that the owner deploys. See [deploy](docs/guides/deploy.md).
