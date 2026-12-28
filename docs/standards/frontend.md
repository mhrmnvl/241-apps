# Frontend engineering standard

Apply to changed behavior in web apps and shared packages. The [root rules](../../AGENTS.md) define tools, dependencies, types and file limits. Read the affected app's `README.md` and any workflow specification before editing.

## Before changing a workflow

1. Trace the entry point, permission, component, query or mutation, generated operation and service owner. For shared code, list every consuming app and the behavior it relies on.
2. Identify the invariant, failure case and observable result. For a bug, reproduce it in a focused failing test before changing production code. Record any difference between an earlier audit and the current checkout.
3. For changed business behavior, document the scope, ownership, compatibility, acceptance cases and recovery in the app's workflow spec. Keep approved rules distinct from pending decisions. Update the spec and tests together when the agreed behavior changes.

## Ownership and data flow

- Views compose the page. Components render typed inputs and emit user actions. Composables own request lifecycles. Keep pure transformations independent of Vue. Reuse the existing feature structure and shared clients. Create a module only when it owns behavior.
- Keep business decisions and authorization in the owning service. Derive UI types from generated contracts and validate input at its boundary. For contract changes follow the [API standard](api.md), regenerate clients and check existing consumers. Keep generated files untouched by hand.
- Include every input that changes the result in the query identity. Isolate private data by authenticated account or by a cache lifecycle that demonstrably prevents reuse between accounts. On scope change, cancel obsolete work where possible and ignore late results. Clear private data on sign-out and permission loss.
- Derive displayed server data from the active query. Keep editable drafts separate. Reopening a dialog with an unchanged cached result must work. A refresh may update confirmed fields only when it cannot overwrite newer edits.
- Use URL state for shareable filters, sort, tabs and pagination. Validate malformed values, preserve unrelated keys and reset pagination only on effective filter changes. Exclude secrets and private free text from navigable URLs.
- Apply selection and ordering before pagination. Use the same selection for rows, totals and exports. Verify ties, an empty page and the last partial page. Fetch all pages only when the user action requires the complete set. Never report partial data as complete.
- Prevent double submission. After an ambiguous write outcome, verify the recorded result before retrying. Bound polling, retries and parallel requests. Stop timers on disposal and scope changes. Keep pending, failed and unknown outcomes distinguishable.

## Where shared code lives

Look here before writing a helper, dialog or table part. Move code here in the same change that gives it a second app.

Pass a picture through `compressImage` (`web-shared/utils/compress-image`) before its size check and upload. `FileDropzone` already does this.

| Location               | Holds                                                                                                                                                                                                                                                     |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `packages/web-shared`  | Rules without a screen: dates, times, money and file sizes (`utils/format`), grades (`utils/grade`), labels, error messages, list reading, uploads and downloads                                                                                          |
| `packages/ui`          | Screen parts without business data: `PageCard` (the frame of every page), tables and their column types, `SelectFilter`, `activeFilter` and `FilterButton`, `ConfirmDialog`, `FilterDialog`, `FormDialog`, `confirmedDelete`, `vDigits`, base styles      |
| `packages/platform`    | Signed-in features used by several apps: session, route guard, app start, profile, address, Excel import, step forms, `UnsavedChangesDialog` (asks before leaving a changed form) and `ReferenceCrudView` (list and form of a simple code and name table) |
| `packages/vite-config` | Build settings and the table of service routes                                                                                                                                                                                                            |

`scripts/check-clones.py` compares blocks of eight or more equal lines between apps and packages and fails when the total in `scripts/clone-baseline.json` grows. Share the new copy. When two files look alike but follow different rules, add them to `allow` with the reason. After removing copies run `python3 scripts/check-clones.py --update`.

These things have one form, and ESLint (`packages/eslint-config`, the same for every app and shared package) rejects the others:

- A query key comes from `queryKeys.ts`: `src/shared/queryKeys.ts` of the app, or the file of a feature that nothing else reads. A mutation refreshes a list through the same key.
- A permission is asked with `can(...)` from `useRoleGuard`; several names mean any of them. A menu item names its permission in `requiredPermission`; `useMenuVisibility` hides the rest, in the sidebar and in the page search. A role name in the code is refused.
- A table is a `DataTable` from `packages/ui`; only that package imports `@tanstack/vue-table`.
- A source file has at most 220 non-empty lines. Split it by what a part does.
- An action that no button takes back, that moves money or that students and parents see at once asks first. The question says what happens. Give an `ActionCell` item a `question`, use `ConfirmButton` for a button, and `ConfirmDialog` where a page needs more than that. A dialog that already shows what is decided is the question itself. Every other action starts at once. A form page that can lose changes adds `UnsavedChangesDialog` from `platform/layout`.

## Rendering, lifetime and network

- Write every route component lazily: `component: () => import('./View.vue')`. A wrapper that takes the loader, such as `sebGated`, is allowed. Wrap signed-in pages with `appShellRoute` and use `notFoundRoute` for the catch-all. Start an app with `mountApp` from `@mts241alikhlash/platform/app` and configure its shell once with `provideAppShell` in the `setup` option. Guard routes with `createRouteGuard` and set page titles with `installRouteTitle`, both from `@mts241alikhlash/platform/auth`. `src/app/providers/routeAccess.json` records who can open each route; update it with `vitest -u` only when an access change is intended. `bun run check:routes` rejects component identifiers and static `.vue` imports in route files.
- Every app has `src/app/providers/pages.spec.ts` with `testEveryPage(router)` from `@mts241alikhlash/platform/app/testing`. It opens each route twice: with sample answers built from `contracts/`, where Vue may not warn and no part may fail, and with every service down, where the page must show a `role="alert"`. Name a page in `toastIsEnough` only when it is a form that still works without its choice lists. A list page never shows "Belum ada …" for a request that failed, also not when an earlier request, such as the semesters, is the one that failed.
- Trace the first useful render from route entry to required data. Start independent reads together within a bound. Delay optional panels until needed. Prefer an existing scoped detail operation over walking a directory for one ID. Compare request waterfalls before and after.
- Keep expensive filtering, sorting and formatting outside repeated row rendering. Derive one reusable result per effective input. Use stable row keys and preserve object identity where meaningful. Check a one-row edit against a large list for unrelated renders and focus loss.
- For large collections prefer server paging. Consider virtualization only after measuring DOM cost and checking keyboard selection, screen-reader navigation, search, printing and exports. Keep complete export paths independent of visible rows.
- Inspect production output for imports that pull optional modules into the entry through shared exports. Compare entry, mandatory route and total bytes. Test authenticated and public entry, direct links, route changes and lazy-load failures.
- Tie polling to the active account, route and immutable request scope. Set the busy state before dispatch. Allow one outstanding poll per job. Pause optional work in hidden tabs, resume with one current read and stop on terminal state, deadline or disposal. An empty result cannot prove an unrelated job completed.
- Release subscriptions, timers, observers, pending requests, object URLs, large file buffers and detached DOM references when ownership ends. Repeat open, replace, close and unmount with an earlier request still pending. Verify resources return to baseline after settling.
- Track explicit field edits separately from displayed values. Send only intended updates according to the [API semantics](api.md). For full replacement require current version evidence or an explicit conflict path. Never turn an untouched field into a destructive clear.

## Performance and acceptance

Every app and shared package marks its modules as free of side effects (`sideEffects` in `package.json`), so an `index.ts` does not pull unused code into the first download. Code that must run at start belongs in `src/app/main.ts`.

Use the [measurement protocol](performance.md) for performance claims and cross-app changes. For implementation-only work preserve layout, labels, focus, navigation, event ordering and existing user actions. Record any required behavior change as a separate decision.

Avoid per-row requests. Batch distinct keys and request only necessary fields. A page about several classes, funds or students sends one request with the whole list; the service adds the results up. Keep heavy optional editors and print tools outside unrelated entry paths. Before sharing code, compare behavior, ownership, cleanup and all consumers.

Isolate component tests from live services. Stub the transport, including secondary lookups and background refreshes. Fail the affected test on unexpected requests. Exercise expected errors explicitly. Restore clocks, unsubscribe listeners, stop polling and dispose query clients after each test. Report any unexpected network activity even when the suite exits successfully.

| Change            | Evidence required                                                                                                                           |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Read or cache     | Cold and warm request counts, response identity and a delayed response after scope change                                                   |
| Write             | Exact payload, prevention of duplicate effects, rejected request, lost response and recovery                                                |
| List or export    | IDs, order, total and relevant aggregates across page boundaries                                                                            |
| Performance claim | Same data, build mode, cache conditions and concurrency before and after. Repeat runs and report variability, errors and the actual metric. |
| Shared package    | Package tests and representative consumer checks for each affected behavior                                                                 |

Use the [UI checks](ui.md) for visible changes and the [testing standard](testing.md) for regression coverage. Run the affected app's validation; the [full gate](testing.md#full-gate) follows in the pull request. Inspect the final diff, report commands, failures and skipped checks, and distinguish automated evidence from unverified interactions. Never weaken a check or update an expectation solely to make a failure disappear.
