# portal-web

## Purpose

Public school portal and internal CMS admin panel for MTs Persis 241 Al-Ikhlash: landing page, news, articles, announcements, agenda, gallery albums, custom pages, navigation menu, taxonomy, homepage sections, and school profile editorial management.

## Depends on

- `@mts241alikhlash/ui` (UI components, Standard Schema / Zod form engine, theme), `@mts241alikhlash/platform` (SSO auth, profile, layout), `@mts241alikhlash/web-shared` (typed `createServiceClient`, `unwrap`, `unwrapPage`, `unwrapBlob`, `useQueryState`, error handler, menu visibility, breadcrumbs).
- `@mts241alikhlash/portal-api` (generated client from `contracts/portal/openapi.json`) and `@mts241alikhlash/identity-api`.
- App-local dependencies: `@tiptap/{core,extension-image,extension-link,pm,starter-kit,vue-3}`, `dompurify`, and `jsdom` (devDependency for `DOMPurify` and TipTap tests).
- Local Vite dev server on port `5176`, proxying `portal-service` (`PORTAL_SERVICE_URL`, default `http://localhost:3600`) and `identity-service` (`IDENTITY_SERVICE_URL`, default `http://localhost:3000`).

## Scripts

Run via `bun run --filter portal-web <script>`:

- `dev` — start Vite dev server on port `5176`
- `build` — run `vue-tsc -b && vite build`
- `lint` / `lint:fix` — run ESLint with `--max-warnings=0`
- `typecheck` — run `vue-tsc -b --noEmit`
- `test` / `test:watch` — run Vitest
- `check:comments` — enforce zero code comments across `src/`, `scripts/`, and root configs
- `check:ui` — enforce card override and `FloatingField` UI standards
- `routes:check` / `routes:emit` — validate or emit the routing manifest from `packages/vite-config/service-routes.js`
- `validate` — run `check:comments`, `check:ui`, `lint`, `typecheck`, `test`, `build`, and `routes:check`

## Rules specific to this package

- Preserve `<!-- speckit:meta:start -->` and `<!-- speckit:meta:end -->` in `index.html` verbatim for backend crawler OG metadata injection.
- Route all HTTP requests through `portalClient` (`createServiceClient<PortalPaths>`). Never import `axios`, `vee-validate`, `vue-i18n`, `@tanstack/vue-table`, or `@mts241alikhlash/web-shared/utils/api`.
- Sanitize all rendered portal HTML through `sanitizePortalHtml` / `SafePortalHtml.vue` matching backend `services/portal-service/src/shared/html_sanitizer.rs`.
- Keep every non-test `src/**/*.{ts,vue}` file at or below 220 non-empty lines, with zero comments and zero role-name branching (permission codes only).
