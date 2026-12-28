# Security Standard

- `identity-service` owns accounts, login, sessions, roles, and permissions. Rust services only introspect Bearer tokens via `POST /auth/introspect` with `x-provisioning-token`.
- Introspection uses bounded SHA-256 caching (default TTL 30s) with single-flight coalescing and fails closed with `503 Service Unavailable` when `identity-service` is unreachable, times out, returns non-2xx, or sends invalid JSON.
- Authorization checks permission codes (`<module>.<action>`) only. `SUPER_ADMIN` bypass exists in `crates/service-kit/src/access_control.rs` alone; enforced by `scripts/check-guardrails.py`.
- Roles add up: a person holds one role per task, and a role holds only what its task needs. A homeroom teacher has `TEACHER` and `HOMEROOM_TEACHER`, because `HOMEROOM_TEACHER` holds only the work for the own class and its pages also read years and semesters through `TEACHER`. Never copy the permissions of one role into another to save an assignment.
- Self-service routes (`/me/...`) use dedicated routes and `.read-own` permissions, scoped strictly to `AuthenticatedUser.user_id`.
- Inter-service endpoints validate `x-provisioning-token` with constant-time comparison (`subtle::ConstantTimeEq`). The gateway empties this header on every request from outside, so these endpoints answer only calls inside the Docker network.
- Single-school deployment: no `organizationId`. Never expose secrets or internal stack traces in responses.

## Access and identity checks

- Map each action to the principal, permission, allowed resource IDs and side effects. Recheck scope on the server for reads, counts, downloads, background status and writes. Compare alternate routes that perform the same action. Document intended delegation and verify the narrower scope explicitly.
- Test the permitted user, an authenticated user outside the class or assignment, a user with read-only access, a revoked session and an unavailable identity dependency. A denied operation must disclose no protected records and create no writes or jobs.
- Verify ownership before displaying persisted profile or query data. On account replacement invalidate outstanding callbacks and cached private results. Test a late refresh, multiple tabs, warm cache, sign-out failure and re-entry as another account. Keep any recoverable offline drafts inaccessible to other users.

## Data handling and trust boundaries

- Validate identifiers, relationships, enums, ranges, dates and payload size on the server. Use bound SQL parameters and allowlisted sort expressions. Scope file retrieval to the authorized record and check content type, encoded size, expanded size, entry count and processing time before accepting imports.
- A service has 128 MB of memory. Give upload routes their size limit with `service_kit::middleware::with_upload_limits`, which also lets only a few uploads run at once, and read an imported spreadsheet with `service_kit::spreadsheet::read_first_sheet`, which limits the unpacked size, the columns and the rows. Never load a whole sheet as a range: one value in the last cell fills the memory.
- Escape untrusted text for its output context, including generated HTML, print layouts and spreadsheet cells. Test representative special characters and verify that text remains literal. Keep uploaded content separate from trusted application assets.
- NIK, birth place and date, email and phone of a person travel in one `personal` object. It is `null` without `students.read-personal` or `employees.read-personal`, and a search never matches a hidden value. People still read their own data through `/me`.
- Limit returned fields and cache lifetime to the purpose. Exclude credentials, session material, student data, grades, answers and document contents from diagnostic output. Check success, failure, retry and export paths with synthetic markers. Preserve required attribution in restricted audit records.
- Before adding a dependency or changing CI trust, record the need, origin, maintained alternative, license, updated lockfile, enabled features and privileges. Isolate untrusted contributions from release credentials. Review generated outputs and publishing permissions independently of compilation.
