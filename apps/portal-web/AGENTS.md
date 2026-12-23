# portal-web

Vue 3 + Vite 8 public portal and CMS SPA (dev port `5176`, proxying `portal-service` on `:3600` and `identity-service` on `:3000`).

- Read [README.md](README.md) and root [AGENTS.md](../../AGENTS.md) before editing.
- Run `bun run --filter portal-web validate` (and `routes:emit` if `packages/vite-config/service-routes.js` changes) before claiming done.
- Zero comments in source/scripts/config, zero forbidden legacy imports, zero role-name branching, `<= 220` non-empty lines per non-test `src/**/*.{ts,vue}`, and preserve `<!-- speckit:meta:start -->` / `<!-- speckit:meta:end -->` in `index.html`.
