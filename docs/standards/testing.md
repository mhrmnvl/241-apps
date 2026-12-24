# Testing Standard

- Follow TDD: write a failing test, verify it fails for the expected reason, write minimal code to pass, verify green, then refactor.
- **Pure domain rules (`domain.rs`):** fast unit tests with zero DB and zero mocks, including `Asia/Jakarta` UTC-midnight boundaries.
- **Repository functions (`repo/*.rs`):** every SQL query and command must have a `#[sqlx::test]` running against PostgreSQL 16 with full migrations applied, including concurrency race tests (`SELECT ... FOR UPDATE`) and pagination tie-breaker tests.
- **HTTP & platform adapters:** full Axum `Router` tests via `tower::ServiceExt::oneshot` + `wiremock` for `identity-service`, `student-service`, `hr-service`, and `academic-service`.

## Regression evidence

Exercise the smallest boundary that can reproduce the failure. Cross a real boundary when serialization, SQL constraints, transaction scope or generated types are part of the risk. Expected values must be independent of the implementation under test.

| Risk                    | Required case                                                                                                             | Assert                                                                                     |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Partial update          | Omit a field, set a value, explicitly clear it, then save a different row from an older client                            | Untouched values and authors survive. Explicit clears affect the selected field only.      |
| Concurrent writes       | Use a synchronization point to force both commit orders, including an initially absent row                                | No lost accepted update or invalid state. Check stored rows and side effects after commit. |
| Replayed job            | Deliver the same operation twice, then an older revision after a newer one. Lose the response after success.              | One intended durable effect, stable outcome and a safe reconciliation path                 |
| Lookup and pagination   | Empty, exactly one page, one past a page, tie, changed filter and failed secondary lookup                                 | Exact IDs, order, totals and selected export agree. Required failures stay visible.        |
| Account or scope switch | Warm the cache, delay a response, change account or scope and complete the older response                                 | No private data, stale action or write leaks into the new context.                         |
| Clock and network       | Fix the business clock before setup. Check both sides of Jakarta midnight and a no-op. Simulate timeout and cancellation. | No dependence on today's date, machine zone, test order or a running app.                  |

## Full gate

This section is the only place that says where and when the full gate runs. Other files link here.

- **Where:** on GitHub, in a pull request to `dev` of `mhrmnvl/241-apps`. The workflow [validate.yml](../../.github/workflows/validate.yml) runs it.
- **Proof:** the check `ci-ok` passed on the last commit of the pull request. Nothing else allows a merge into `dev`.
- **On your computer:** focused checks for what you changed, not the full gate. For a service `cargo clippy -p <service> --all-targets -- -D warnings` and `cargo nextest run -p <service>`; for a web app `bun run --filter <app> validate`; for a script its own tests.
- **When it fails:** fix the cause on the same branch and push again. Run a failed job again without a change only when the cause is outside the code, and write down which cause.
- **What runs:** a pull request runs the jobs for the changed paths. A push to `dev` or to a branch `hotfix/...` runs all jobs. Only a commit on which such a run passed may be released, and the workflow Deploy checks that.
- **Which checks:** these files hold the list, and the workflow only calls them, side by side. Change the list there, not in a document.
  - Rust: [gate.sh](../../scripts/gate.sh) with the stages `lint`, `test` and `contracts`.
  - Web: `fe:shared` in `package.json` and the script `validate` of each app.
  - Server files: [infra/tests/run.sh](../../infra/tests/run.sh) and the tests in `infra/backup/tests`.
  - The move to production: [infra/move/tests/run.sh](../../infra/move/tests/run.sh). `server_test.sh` in the same folder needs a computer with its own Docker inside a container; run it by hand after a change to `move.sh`, `deploy.sh` or `infra/host`.
- **Without GitHub Actions:** if it is not available, `bash scripts/gate.sh` without a stage runs all of Rust and web. Together with the two `run.sh` above, on the exact commit and with exit code 0, it is the replacement. Say so in the report.
- **Before a push:** the repository is public. No secrets, no server address, no data of real people.

## What the checks cover

| Check                                                           | Automated coverage                                                                                                                                                          | Separate evidence                                                                                                                                                                                               |
| --------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Rust guardrails](../../scripts/check-guardrails.py) and Clippy | Source comments, production and test file budgets, selected role patterns, calls to other services outside `service-clients`, personal fields in lists and configured lints | Domain isolation, business authorization, lock scope and SQL behavior                                                                                                                                           |
| [Service graph check](../../scripts/check-service-graph.py)     | Services that call each other in a circle, and calls made by identity                                                                                                       | Whether an edge is needed at all, and calls through an address that is built in another way                                                                                                                     |
| [Error code check](../../scripts/check-error-codes.py)          | Shape of each refusal code, its Indonesian sentence, the values that sentence needs, unused and repeated sentences                                                          | Codes passed on through a variable, field names without a label, and whether the sentence helps the reader                                                                                                      |
| [Permission check](../../scripts/check-permissions.py)          | Every permission in the catalog is checked by a service, and every permission that a web page asks for is in the catalog                                                    | Whether the page and its endpoint ask for the same permission                                                                                                                                                   |
| [API shape check](../../scripts/check-api-shape.py)             | One form in the contracts for deletes, search, periods, dates and paths by owner, with a list of reasoned exceptions                                                        | Whether a client outside this repository still uses an old name                                                                                                                                                 |
| [Clone check](../../scripts/check-clones.py)                    | Equal blocks of eight or more lines shared by different apps, packages or services, against a saved total                                                                   | Copies with renamed variables, copies inside one app, and whether an allowed pair still differs for its stated reason                                                                                           |
| [English names check](../../scripts/check-english-names.py)     | Indonesian words in names of files, folders, functions, variables and types, against a word list                                                                            | Words that are not in the list, field names inside strings and SQL. The two assessment packages may not get more such names than the saved total; they follow after the move together with their database names |
| [Wording check](../../scripts/check-wording.py)                 | Words that the interface must not use, with the word to write instead                                                                                                       | Texts saved in the database and issued documents, which keep their words                                                                                                                                        |
| Contract emitters and `bun run api:check`                       | Reproducible emitted documents and generated client files                                                                                                                   | Intended operations, compatibility, actual permissions, semantic response and error changes                                                                                                                     |
| `bun run fe:validate`                                           | Generated clients, configured formatting, shared checks, shared tests and app validation scripts                                                                            | Inspect each app's script and exclusions. Review uncovered test file budgets, visual behavior, lifecycle and performance.                                                                                       |
| [Validation workflow](../../.github/workflows/validate.yml)     | The [full gate](#full-gate): jobs for the changed paths on pull requests, all jobs on pushes to `dev`                                                                       | Check which jobs ran. Root documentation alone may select neither job.                                                                                                                                          |
| [gate.sh](../../scripts/gate.sh)                                | Formatting, Clippy, guardrail tests and scan, workspace tests, emitter checks and frontend validation                                                                       | It stops on failure. Record skipped stages. It does not measure capacity, restore backups or verify every rule above.                                                                                           |

## File size budgets

Production `.rs` files stay at or below 200 non-empty production lines, counted with `#[cfg(test)]` blocks excluded. Integration test files stay at or below 400 non-empty lines, counted in full because a test file is test code. Both limits are enforced by `scripts/check-guardrails.py`, which has its own cases in `scripts/test_check_guardrails.py`.

Test functions stay at or below 50 lines. That limit is already enforced for every target by `clippy::too_many_lines`, denied in the workspace lints with the threshold set in `clippy.toml`.

Files that were already over the test limit are frozen at their current size in `scripts/test-size-baseline.json`. A frozen file may shrink but never grow: add the new cases to a new module instead, and remove the entry once the file is split. Split by domain responsibility and keep every assertion. Follow the existing sibling-module layout, `tests/<suite>.rs` declaring `#[path = "<suite>/<module>.rs"] mod <module>;`, so the suite stays one test binary.

## Completion record

Run focused suites first. Use a migrated disposable database for service tests. Then the [full gate](#full-gate) must pass before you claim completion. Report the run and the jobs that did not run. When you run `gate.sh` yourself, it uses nextest, cargo-deny and cargo-machete only when they are installed: report missing tools and the stages that you did not run.

Record revision and local changes, changed invariant, test names and counts, commands and exit results, unexpected network activity, skipped checks, remaining risks and recovery. Validate new or changed documentation links and examples separately. Confirm that advice marked as automated has a real check and a failure case. For proposed exceptions record the exact scope, justification, compensating check, decision owner and removal condition. Existing hard rules remain in force.
