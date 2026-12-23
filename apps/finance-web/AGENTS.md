# AGENTS.md: finance-web

Read [README.md](README.md) first, then the root [AGENTS.md](../../AGENTS.md).

## Standards that apply

- [frontend](../../docs/standards/frontend.md): feature structure, shared packages, routing
- [ui](../../docs/standards/ui.md): pages, cards, fields, dialogs, tables
- [api](../../docs/standards/api.md): response envelope and generated clients
- [testing](../../docs/standards/testing.md)

## Working here

- Import shared code only through `@mts241alikhlash/platform/<feature>`, `@mts241alikhlash/ui`, and `@mts241alikhlash/web-shared`.
- Never check role names in `src/`; filter menus, routes, and buttons solely via `finance-*` permission codes.
- Keep zero comments in `src/**/*.{ts,vue}` and keep every non-test source file `<= 220` non-empty lines.
- Changing which service owns a prefix: edit `packages/vite-config/service-routes.js`, then run `bun run --filter finance-web routes:emit` and check `routes:check`.
- Check of this app: `bun run --filter finance-web validate`.
