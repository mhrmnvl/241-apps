# Web interface standard

Apply to new or changed user journeys. Reuse the existing shared UI components, variants and design tokens. Preserve the established page structure and Indonesian terminology across apps.

## Interaction checks

| Surface | Required behavior | Check |
|---|---|---|
| Page or card | Give each section a meaningful heading. Build a page on `PageCard` (`subtitle` for the line under the title, `badge` for a status) and use shared card variants; `check:ui` refuses a hand-made page frame. Keep primary actions reachable on narrow screens. | Long names, text wrapping, zoom and keyboard order |
| Data view | Distinguish first load, no records, no matches, failed refresh and permission denial. Mark stale data visibly. Show a failed load with `ServiceUnavailable` and its retry. | A failed refresh never looks like a successful empty result. |
| Form | Use shared fields with persistent accessible names, associated errors and an explicit submit action. Retain valid input after failure. | Keyboard submit, invalid input, retry and two rapid clicks |
| Dialog | Provide a title, intentional initial focus, keyboard navigation, safe dismissal and focus return. If closing risks losing work, explain the consequence. Build a dialog that saves a form on `FormDialog`: it cannot be closed while it saves. Give any other dialog that saves `:busy` on `Dialog` for the same lock. | Open, cancel, reopen with cached data, switch context during a request |
| Table | Use semantic headers, stable row identity, visible sort and page state, and named row actions. Keep essential actions reachable when columns overflow. `DataTable` draws one bar: search in `#search`, filters in `#filters`, buttons in `#actions`, also on phones. A list with three or more optional filters passes `:active-filters` (built with `activeFilter`); the filters then sit behind "Filter", with the active ones as chips. A filter that a page cannot work without stays visible. A table with ten or more columns gets "Kolom" by itself. | Reorder equal values, change page, return with Back, open an action by keyboard |
| Print or export | State the scope, preserve ordering and totals, escape untrusted text and clean up resources on error or cancellation. | Empty result, long content, page break, blocked print tab and interrupted download |

Use concise Indonesian labels for the actual action. Write one word per action: "Ubah", "Impor", "Ekspor", "Atur Ulang" and "Kata Sandi". The names of the apps come from `packages/web-shared/src/constants/app-names.ts`, which follows the identity catalog. `scripts/check-wording.py` rejects the other words. Give icon-only controls an accessible name. Communicate status with text and announce important asynchronous changes without moving focus unexpectedly. Keep visible focus, readable contrast and recovery actions. Localize dates in school time and preserve numeric precision. Display missing values separately from zero.

## Verification

For internal optimization preserve the visible interface. Compare available actions, label text, keyboard order, validation, selected rows, filters, navigation and print content on the same fixture. Check behavior during a delayed request and after cancellation. Treat an intentional interaction change as a separate requirement.

For layout changes include narrow and wide screens, enlarged text, long Indonesian labels and reduced motion. Check that sticky controls never hide focused fields, status remains understandable without color and keyboard users can leave every overlay. For printed multi-page records check the first and last record, page boundaries, repeated headings, signature position and absence of private content from another selection.

Test accessible names, state changes, emitted actions and recovery with the existing component and router suites. Run available app UI guardrails. Retain checks for keyboard behavior, reflow, contrast and printed layout in the review record until exercised. Run browser automation only when explicitly requested. State which visual checks remain unverified.
