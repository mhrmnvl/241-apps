# assessment-web

- Before editing, read the [app guide](README.md), [root rules](../../AGENTS.md) and [assessment workflows](docs/workflows.md). Match the affected workflow to its acceptance cases. Keep drafts separate from active requirements.
- For score edits, publication, classroom locks, RDM or performance work, check the [assessment review and regression cases](../../docs/standards/assessment.md) across the web and service boundary.
- Follow the root dependency, comment, permission and file size rules. Check changed tests against the same 220 non-empty line limit during review because the automated size check skips them.
- If `packages/vite-config/service-routes.js` changes, run `bun run --filter assessment-web routes:emit` and review the manifest. Run `bun run --filter assessment-web validate` before you open a pull request; the [full gate](../../docs/standards/testing.md#full-gate) runs there.
