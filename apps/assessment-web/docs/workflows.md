# Assessment web workflows

Use the [frontend standard](../../../docs/standards/frontend.md) and [UI standard](../../../docs/standards/ui.md) for every affected surface. This document describes the app-specific behavior to preserve and a deferred proposal for RDM. The audit references use completed revision `03c3405`. Reproduce each finding against the intended working revision before deciding whether a fix is needed.

## Scope and ownership

Review assessment-web and assessment-service together. Preserve the visible UI and interactions during internal work. Use existing feedback for [assessment failures](#assessment-failure-messages) and [unavailable published reports](../../../docs/standards/assessment.md#unavailable-published-reports). Use the [cross-layer review](../../../docs/standards/assessment.md) to prioritize integrity, compatibility and performance. The dialog proposal below remains deferred. Keep unrelated screens, services and shared packages outside the change. Extend shared code only after checking all existing consumers.

Follow the [classroom publication policy](../../../docs/standards/assessment.md#classroom-publication-policy) and [publication archive](../../../docs/standards/assessment.md#publication-archive). Retain “Terbitkan” and “Batalkan Terbit” on each eligible row, both class actions and both homeroom actions. Withdrawing one card does not reopen grading while another is published. Keep the archive outside web reads.

Use [individual publication intent](../../../docs/standards/assessment.md#individual-publication-intent) only for the single-card PATCH. Trace `RaporView.vue`, `useRaporList.ts` and `raporApi.ts`. Capture the action once and forward `targetPublished: true` for “Terbitkan” or `targetPublished: false` for “Batalkan Terbit”. Assert the exact body, including false. Keep all four class and homeroom request shapes intact.

Treat HTTP 200 as confirmation of the requested state, including a no-op or successful repair. Preserve the existing response shape and refresh from the authorized result. Never flip the local flag based solely on the click. Leave completeness checks to the service. Keep the existing missing-grade warning and server-side 400 prerequisite. After a lost response refresh authorized state without sending another mutation.

The shared query client sets one retry with a 400 ms delay under `queries`. The publication mutation has no such setting. The shared service client has a separate 401 refresh path. Test authentication replay and a lost response separately. Exercise a double click with the same target and a manual action after navigating away and back. The query delay does not bound manual actions. Revisit revision protection when the contract inventory is reconciled.

### Score read callers

The registered grading route loads `StudentScoreGradingView.vue`. Its `useStudentScoreGrading.ts` roster query runs with a nonempty `assessmentItemId`. Preserve authorized grading and supervised correction access. Verify an unrelated item returns no roster or item metadata.

No page makes a staff `listScores` call. The dashboard and personal score view use the separate `/student-scores/me` route, which can omit filters. Verify identity binding there independently.

Test the [student score read policy](../../../docs/standards/assessment.md#student-score-read-policy) with an enrollment shared by two subject teachers. Confirm the authorized subset and total across pages. A restricted staff request without sufficient scope must surface an access failure. Never retry with broader filters or show cached grades from another account. Preserve unfiltered personal reads and authorized global reads.

### Assessment failure messages

The shared client in `packages/web-shared/src/utils/service-client.ts` wraps the response in `ServiceRequestError`. Its `code` carries the server error code. The general translator reads messages and supplies generic status fallbacks. In `apps/assessment-web/src/shared/api/errorMessage.ts` handle the known Assessment codes before general translation. Preserve existing outage and unknown-error handling. Never display an arbitrary server message as a substitute for a reviewed translation.

- For HTTP 409 with `MANUAL_FINAL_REVIEW_REQUIRED`, show “Nilai akhir belum disimpan. Minta pengelola penilaian meninjau koreksi nilai yang masih aktif.” through the existing error toast. Keep the draft and editor open. Do not report success, clear adjustments or retry automatically.
- For `REPORT_CARD_SNAPSHOT_UNAVAILABLE`, use the existing print failure flow and explain that the published report needs review. Never retry as a draft. An optional roster hint cannot identify every malformed nested snapshot. Use the restricted inventory to diagnose affected pupils until a visible marker is approved.

Test through the client response wrapper, `assessmentErrorMessage`, `notifyAssessmentError` and `useFinalScores.ts` with the actual error envelope. Exercise a recognized conflict, a different 409, a malformed body and a service outage. Verify one localized notification, preserved draft and zero unintended requests.

### Score editing and printing

Follow [effective score semantics](../../../docs/standards/assessment.md#effective-score-semantics). The list displays effective `score`. The editor loads source `score` and nullable `adjustedScore` from the roster. Test source 78 with adjustment 82, a zero adjustment and a clear that reveals 78. Never label the latest intervention actor as the author of the displayed grade.

Include the [manual final editor](../../../docs/standards/assessment.md#manual-final-policy) in dirty-field tests. `useFinalScores.ts` passes the entire class to `buildManualScorePayload` in `finalScoreHelpers.ts`. Compare normalized drafts with the loaded manual finals. Verify one pupil edited among 32 yields one entry, a deliberate clear sends explicit null, zero survives and a reverted edit sends no request. Update the existing all-pupil expectation in `finalScoreHelpers.spec.ts` as an intentional change. Preserve rejection of `.` and `80.5.5`. A malformed edited value prevents the entire request, including otherwise valid edits. Retain edits on a review conflict and use existing failure feedback. Never retry by clearing an adjustment.

Implement the [database protections](../../../docs/standards/assessment.md#score-ownership-and-deletion) before changing payloads. Preserve the distinction between editing a source and editing its adjustment in both input rendering and serialization. `keepsAdjustment` currently selects the input value as well. Remove the flags only after testing that an exam edit still targets the adjustment and a reverted edit sends nothing.

For [concurrent grading](../../../docs/standards/assessment.md#preserve-corrections-during-concurrent-grading), compare normalized drafts against the loaded baseline in both `useStudentScoreGrading.ts` and `useScoreAdjustments.ts`. Omit untouched fields and rows. Preserve zero and intentional clears supported by the existing payload. A reverted edit sends no request. Keep unsaved edits on failure and reset the baseline only for confirmed saves in the same scope. Do not add a revision field in this step.

The print roster in `usePrintRapor.ts` and the editor in `useHomeroomData.ts` share `GET /homeroom/classrooms/{classroomId}/data`. Check both consumers when the proposed optional `reportCardStatus` arrives after contract reconciliation. Treat absence as unknown and readiness as advisory. The editor needs only the [frozen class lock](../../../docs/standards/assessment.md#frozen-publication-scope). An empty roster can still be locked after a transfer. Test the registered source classroom in `HomeroomScoreStatusView.vue` with an authorized manager and zero pupils. Confirm the final-score response supplies `isLocked: true` and “Buka Kunci Nilai” withdraws only the source publications. A failed or pending lookup cannot establish an unlocked state. Never derive the lock from visible pupils or the report list’s `allPublished` flag. Benchmark this GET for both consumers. Keep status screening off the write path. Keep row presentation unchanged during this phase. The separate `getClassData` and `getStudentData` calls must enforce current validity regardless of cached roster status.

For an unavailable published report, reuse the existing error handling in `usePrintRapor.ts`. Close the pending tab, release the busy state and explain that review is required. Assert that neither HTML generation nor printing starts. One invalid publication blocks the entire class print before rendering. Keep unaffected pupils individually printable. Staff and student detail must clear any earlier result for the affected card and show the failure through existing feedback. Preserve the valid draft flow, authorized biodata merge and normal print design. Never retry a failed official read as a live draft.

| Workflow                                               | Invariant                                                                                                             | Acceptance cases when touched                                                                                           |
| ------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| Teacher and student dashboards, teaching and lookups   | Show only the current user's permitted classes, assignments and records.                                              | Denied secondary lookup, empty roster, user switch with an earlier request pending                                      |
| Assessment items, weights and student scores           | Keep assignment, semester, enrollment and item identity. Preserve the difference between an unset score and zero.     | Edit during refresh, invalid weight, rejected save, retry without duplicate writes                                      |
| Exam adjustments and final scores                      | Preserve service-calculated scores and explicit overrides. Identify the selected exam unambiguously.                  | Two same-title events in either order, concurrent correction, successful empty 204 response                             |
| Class attendance                                       | Retain the correct pupil, schedule and school date. Keep class attendance separate from staff and kiosk attendance.   | Missing optional time slot, Jakarta day boundary, duplicate submission, read-only access                                |
| Extracurricular, cocurricular and homeroom records     | Keep edits attached to the intended pupil, activity, class and term.                                                  | Switch class with unsaved input, missing enrollment, failed save followed by retry                                      |
| Report cards, formats, final score and legger printing | Use service results and preserve published snapshots. Keep client printing in the existing shared print path.         | Single and bulk publication, tied scores, long names, empty subjects, page breaks, blocked tab and signed-out access    |
| RDM accounts, exchange and delivery                    | Keep credentials out of query keys, URLs, logs and stored drafts. Acknowledgement of a batch does not prove delivery. | Cold and warm account query, invalid template, partial failure, delayed response, wrong semester and missing permission |

### Empty teaching assignments

With `teaching-assignments.delete`, open “Penugasan Kosong” and select a semester. The assessment service supplies both the options and the eligible rows. It checks assessment history and published report cards, and the academic service checks timetables. The regular academic delete stays restricted.

Confirm the teacher, class and subject before removal. A refusal refreshes the list. An uncertain removal stays at the top and blocks report publication for the class. Press “Hapus” again to finish. A completed removal disappears from the list.

## Deferred dialog proposal

**Goal.** A teacher reopening “Kirim ke RDM” for the same assignment has a usable dialog even when the account response is identical. Opening the dialog must never trigger a grade write. This is audit finding 17.

### Approaches

Use the active account query as the source of verification state. Keep editing, confirmation and the current operation result local to the dialog. Clearing the shared query on every open would add work for other consumers. Maintaining a second account copy needs synchronization on every change, including unchanged refresh results.

### Evidence and boundaries

Under `src/features/assessment/rdm/`, inspect `components/RdmPushDialog.vue`, `composables/useRdmPush.ts`, `queryKeys.ts` and `components/RdmPushDialog.spec.ts`. The composable clears its local account on open and watches the query data for a change. A successful refresh may return the same data. The current test helper creates a fresh query client on each invocation. Exercise a second opening on the same mounted instance and query client.

Keep the current API, credentials form, account replacement and explicit resend confirmation. Use synthetic accounts and a mocked transport. No live RDM writes, new dependencies, backend changes or global session redesign in this dialog proposal. If account isolation cannot be established at the existing boundary, suppress the action and document the shared prerequisite.

| Scenario                                              | Observable result                                                                                                                     |
| ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Cold open, permitted user                             | Show loading, then the verified account and one “Kirim” action. No send request.                                                      |
| Close and reopen with identical verified data         | The action is available after a successful refresh. No duplicate concurrent account reads or grade writes.                            |
| Refresh pending or failed                             | Disable sending until verification succeeds. Show a recoverable error on failure. Keep account data from another user hidden.         |
| Unverified or replaced account                        | Require successful verification before sending. Canceling replacement restores the correct account.                                   |
| Assignment or signed-in user changes during a request | Discard the old result and confirmation. Never submit the earlier action against the new scope.                                       |
| Double click or resend challenge                      | One write for the selected assignment. Require separate confirmation for a resend. Preserve the comparison result on failure.         |
| Lost response                                         | Show “Status pengiriman belum diketahui. Periksa RDM sebelum mengirim lagi.” Never retry automatically or infer permission to resend. |

### Recovery boundary

The teacher endpoint accepts `assessment-items.rdm` and records no batch ID. The semester status endpoint requires `assessment-items.rdm-push-all`. See [the service handlers](../../../services/assessment-service/src/modules/rdm/http/push.rs). Never request bulk status on behalf of a teacher who only has individual access. A new POST can change remote data, so never use it as a status probe.

After an uncertain result, ask the teacher to verify the destination and scores directly in RDM. Offer no automatic resumption on reopen. A deliberate new send starts with `confirmResend: false`. Only a new explicit resend challenge for the same assignment and account followed by the teacher's confirmation may set it to true. A generic conflict or network error cannot authorize this. Verify that reopening makes zero POSTs and that a previous challenge cannot survive an account or assignment change.

The dialog alone cannot prove receipt across sessions. Durable reconciliation would require a separate teacher-scoped operation and a request identifier. Keep that decision separate from restoring the account dialog.

Record exact request counts and payloads for both openings. Test failure before the fix and success afterward. Revert the isolated dialog change if it exposes another account or enables an unverified write. A rollback cannot undo a remote delivery.

## Separate service-dependent proposals

| Audit finding          | Required evidence before declaring the workflow fixed                                                                                                                                                                                                                              |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1. Score receipt       | Exam and Assessment prove atomic receipt, stable replay and preserved manual corrections. Deliver 68, then 74, then the earlier 68. The accepted score stays 74.                                                                                                                   |
| 2. Publication         | In a two-pupil class, A has three scores of 90 and B has two. Verify B's 60 average and second place in detail, stored card and frozen print. Repeat single and bulk publication in both orders. For ties follow the [glossary](../../../GLOSSARY.md). Keep ranking on the server. |
| 5. RDM destination     | Verify the authenticated remote year and semester before a write. A mismatch or unverifiable term sends zero grades. Keep live delivery disabled in tests.                                                                                                                         |
| 6. Adjustment identity | Carry event identity through selection, cache, read and write. Reject ambiguous legacy requests. Assert the other event remains unchanged.                                                                                                                                         |
| 16. RDM status         | Verify assignment membership against full snapshots. Correlate completion to the accepted batch ID. Test empty, partial, failed and interrupted batches. Bound polling and preserve a manual status check.                                                                         |

These proposals require separate approval and compatible service contracts. A successful dialog test cannot establish their correctness.

## Review record

For each affected workflow record the revision, changed behavior, consumer impact, failing and passing test names, actual validation results, remaining risk and recovery action. For performance claims include comparable measurements and output parity. Follow the [root rules](../../../AGENTS.md) and the [full gate](../../../docs/standards/testing.md#full-gate). Keep deferred visual checks explicit.

For API changes, compare the exact added and removed method/path pairs with the intended workflows. Review permissions, request and response schemas, operation IDs, generated clients and callers. Check the [contract tests](../../../services/assessment-service/tests/openapi_contract_tests.rs) for expected paths, counts and references. Change a count only after confirming the underlying operations. Run both the schema assertions and the emitted-document comparison.

### Local observations on 19 December 2026

The working tree included changes beyond `03c3405`. These observations guide follow-up checks. Repeat them on a fixed candidate before comparing performance or claiming a fix.

- The app validation passed 149 tests across 65 files. Two requests for the classroom report identity section returned 404 from localhost during tests. Isolate the issuing test and stub that read before treating the suite as independent of local services.
- The root gate stopped in the assessment contract test. The working contract contained 70 paths and 91 operations. Assertions expected 69 and 90. The emitted-document comparison passed. Confirm the intended operations before changing any expectations.
- The 20:13 local build's HTML referenced one entry script, `dist/_app/index-D4W_cv9w.js`, and zero module preloads. The script measured 715,182 raw bytes. GNU gzip 1.14 produced 215,246 bytes with `gzip -6 -c` on the named file and 215,228 bytes with `gzip -n -6 -c` without file metadata. Both exceed the 200,000-byte review threshold. The earlier 215,743-byte result used Python compression on a different build artifact. Keep those measurements separate. These figures exclude lazy routes, CSS, fonts and images.
- The build warned that static exports of three auth views in `packages/platform/src/features/auth/index.ts` also appear as dynamic imports in `routes.ts`. Check all consuming apps before changing those exports. Measure both initial and total JavaScript and verify login, SSO and callback behavior.
- Of 418 TypeScript and Vue source files inspected, six test files exceeded 220 non-empty lines. The existing automated file budget skips tests. Split affected suites by scenario when addressing the violations and retain all assertions.
