# Assessment web and service review

Apply [frontend](frontend.md), [backend](backend.md), [API](api.md), [security](security.md) and [testing](testing.md) together. Scope internal changes to one observable workflow. Preserve the current layout, labels, navigation, interaction and print design. Keep visible redesign and new user actions separate. The [web workflow inventory](../../apps/assessment-web/docs/workflows.md) covers the other surfaces and the deferred dialog proposal.

This review covers the 19 December 2026 working tree based on `03c3405`, including local changes. Recheck source references before using them on another revision. The following cases are acceptance requirements for affected work. Findings describe open risks or measured behavior. They do not establish a production incident.

## Standards

Paths below use `apps/assessment-web/src/features/assessment/` for web features and `services/assessment-service/src/modules/` for service modules unless qualified.

| Area                   | Evidence in this checkout                                                                                                                                                                                               | Required check                                                                                                                                                                                                                                                       |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Publication and writes | Every score goes through `assessment/score_writer::write_scores_tx`, which takes the class guard of `shared/classroom_lock.rs` inside the write transaction. Checks before the transaction only answer early.           | Force publication between validation and commit. Exercise bulk, assigned, homeroom, import and exam writes. Verify no forbidden change commits.                                                                                                                      |
| Scope and authority    | Homeroom lock and unlock use `homeroom-records.manage` plus homeroom scope. Direct report publication requires `report-cards.publish`. Both reach publication operations.                                               | Verify the intended delegation with the owner before altering permissions. Test assigned and unrelated classes, a manager without publish permission, and a publisher without management permission. Apply the same classroom and semester lock through every route. |
| Module boundaries      | `report_cards/mod.rs:6` and `report_cards/use_cases/mod.rs:7` expose internal modules to homeroom.                                                                                                                      | Keep shared operations behind the owning module's narrow boundary. Require identical policy and audit behavior through both routes.                                                                                                                                  |
| Batch lifecycle        | `rdm/composables/useRdmPushAll.ts:78–89,144–165,205–209` uses the returned batch ID as the busy indicator and polls a semester in the background. Empty results can end polling and unrelated rows can keep it running. | Submit twice before the first response, change semester, hide the tab, then return an old status. Require one intended dispatch and bounded polling for the correct batch.                                                                                           |
| Class loading          | `teaching/composables/useTeachingClass.ts:52–89` can fetch an entire directory for one ID and drops item pagination metadata at 1,000 rows.                                                                             | Compare a permission-equivalent detail lookup and the current requests. Include a final item at position 1,001. Verify complete category membership, order and totals.                                                                                               |
| Local pagination       | `services/assessment-service/src/shared/pagination.rs` caps local results at 1,000. The shared API standard specifies 100.                                                                                              | Inventory the affected callers and test 100, 101, 1,000 and 1,001. Preserve compatibility until consumers handle smaller pages correctly.                                                                                                                            |

Review repeated semester and assignment selection in `useTeachingSidebarMenu.ts` and `useTeachingClass.ts` for common ownership before extraction. This is a maintainability judgment. Matching query keys alone do not demonstrate duplicate network requests.

## Spec

### Classroom publication policy

**Decision A.** Keep individual publication and withdrawal, class publication and withdrawal, and homeroom lock and unlock. Preserve labels, confirmations, navigation and print layout. A single published, non-deleted card locks grading for the entire classroom and semester. Other classrooms and semesters remain independent. This is the target policy. Individual score handlers currently check only the targeted enrollment.

| Transition                                               | Expected behavior                                                                                                                                                              |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| No published cards                                       | Authorized grade edits may proceed.                                                                                                                                            |
| First card published                                     | Commit a complete snapshot and activate the class lock together. A failed publication leaves no new lock.                                                                      |
| Partially published                                      | Reject grade changes for every pupil, including unpublished pupils, with the existing `409 CLASS_LOCKED` conflict. Allow further authorized publications from the same inputs. |
| One card withdrawn                                       | Keep the class locked while any card remains published. Never change a sibling's published values.                                                                             |
| Last card withdrawn or authorized whole-class withdrawal | Reopen grading only after a successful commit. Recalculate before exposing current draft results or republishing.                                                              |

Compute averages from the complete classroom and semester roster and latest eligible submitted scores, including pupils without generated cards. Count distinct scored subjects across that roster. A pupil with no scores has no average or rank. Round before competition ranking. Store subject values, average, rank and frozen print data from the same calculation. A published result stays immutable while published.

For A with three 90s and B with two, publish B first. Expect B at 60 and rank 2 even without A's card. Reject an edit to A, then publish A at 90 and rank 1. Withdraw B alone and verify A still locks grading. Withdraw A and verify a permitted correction can proceed. Repeat in reverse order, in bulk, through homeroom and with an independent semester. Check 90, 90, 80 separately for ranks 1, 1, 3.

### Authoritative class calculation

Replace the use of `report_cards/repo/queries.rs::find_rank_candidates` in `use_cases/generate.rs::calculate_and_apply_classroom_ranks`. Existing cards and their stored subject rows are outputs. Never use their existence, average or publication state to select the population or denominator.

Resolve the complete eligible classroom and semester roster and matching teaching assignments. Select the latest submitted snapshot per assignment using `submitted_at DESC, id DESC` as in `shared/grading_query.rs::find_latest_submissions`. Use the submitted rows and weights for that version. Never fill missing results from older submissions or unsubmitted edits. Exclude other classes and terms. Require one resolved result per enrollment and subject. Reject unresolved contradictory duplicates before publishing.

Use one class calculation for draft generation, ranking, individual and bulk publication, homeroom locking, internal summaries and print assembly. Apply the item rule, then subject calculation including manual final precedence, then `class_averages` and `competition_rank` over the full roster. Select a single pupil only after calculating the class. Persist and freeze from that same result. Check selected submission IDs again under the class guard. Official reads of published cards use the verified frozen content. Never rerank an existing publication from live inputs.

Run the 90/60 fixture with A missing a generated card and B published first. Compare the subject set, denominator, average and rank in the class result, stored card, detail and print. Reverse publication order and test ties, missing scores, a newer unsubmitted edit and a changed submission during publication.

### Score write priorities

1. Reconcile the 70-path, 91-operation baseline independently of any retirement.
2. Done in December 2026: list, count, roster and single score reads follow the [student score read policy](#student-score-read-policy). POST, PATCH and DELETE of single scores are gone; GET `/student-scores/{id}` stays and follows the same read scope.
3. Retire the four proposed operations only after the baseline review and caller support decision. Pending external evidence must not delay independent safeguards.
4. Establish [effective score semantics](#effective-score-semantics), inventory existing records and verify durable history. Enforce [score ownership and deletion](#score-ownership-and-deletion) in every database writer. Then send only changed fields from all three editors as described in [concurrent grading](#preserve-corrections-during-concurrent-grading).
5. Serialize publication and grade mutations under the same classroom and semester guard. Recheck the publication predicate inside the write transaction. Keep the read-side status projection out of every writer.
6. Reproduce stale edits to the same field with two independent clients after these fixes. Record the outcome before designing a conflict contract. Keep same-field protection open until proven.

### Score access and contract retirement

**Decision A for score writes.** Require assignment ownership or global score management in addition to the route permission. Supervision alone gives access only to supervised corrections through `bulk_upsert_assigned`, including `verify_supervises_all`, `corrected_by_id` and `corrected_at`. A caller who also teaches the assignment follows the existing teaching branch.

**Retired in December 2026.** POST `/student-scores` and PATCH and DELETE `/student-scores/{id}` were removed because no app called them. Scores are written only in bulk, and every source uses `score_writer`: the bulk and assigned routes, homeroom, exam adjustments, exam and RDM imports, and scores delivered by exam-service. Do not add a second writer or bring the single writes back.

A denied write must leave scores and attribution unchanged. A missing employee mapping must deny an unprivileged caller, and a failed ownership lookup must never allow a write. For GET by ID enforce the same read scope as the list before decoration.

**Required even after retirement.** `use_cases/auth_scope.rs` decides which assignments a staff caller may read, and `use_cases/scores.rs::list_staff_scores`, `get_score` and `use_cases/scores_roster.rs::get_roster` ask it first. Client filters select records and cannot establish authority. Intersect authorized scope with filters before counting, pagination and decoration. Check the requested item's assignment before exposing roster metadata or pupils. Fail closed on missing scope or dependency errors. Preserve the independent identity binding on `/student-scores/me`.

### Student score read policy

Every staff score read requires `student-scores.read`. Apply the union of the caller's verified scopes below to list rows, totals, roster and any retained individual read. The service checks permissions and resource relationships only. Role names describe default catalog grants.

| Additional authority                               | Allowed scope                                                                                                                |
| -------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `student-scores.read-all`                          | All student scores within the school. This grants no write authority.                                                        |
| Verified teaching assignment ownership             | Scores for the caller's assignments only. Sharing a classroom with another teacher grants no access to that teacher's items. |
| `homeroom-records.manage` and verified supervision | All assignments in the supervised classroom for that semester only.                                                          |
| None                                               | Deny staff reads outside verified scope.                                                                                     |

Keep `student-scores.read-own` on `/student-scores/me` independent. Resolve the student from the authenticated account. Never use `exam-scores.read-all`, report access or a score write permission as global score read authority.

**Catalog and rollout.** Add `student-scores.read-all` to Identity's permission catalog and default grants for `PRINCIPAL`, `ACADEMIC_ADMIN`, `OPERATOR` and `VICE_PRINCIPAL_CURRICULUM` together. Preserve their base read permission. Leave `EXAM_ADMIN`, `CURRICULUM_STAFF` and `VICE_PRINCIPAL_STUDENT_AFFAIRS` without student-score access from those roles alone. Preserve their existing exam and report functions. Test combined roles and custom grants, including global read without base read and base read without a write grant.

Deploy and verify Identity catalog sync before enforcing the new global read path in Assessment. For populated existing roles, `services/identity-service/src/catalog/sync.rs` applies the delta for previously unknown permission codes. A grants-only follow-up can miss those roles. Test a fresh catalog, an upgraded catalog, a pre-existing code with missing grants and a second sync. Verify effective permissions on existing sessions. Reconcile exceptions explicitly without overwriting intentional revocations. Removing a default grant from JSON alone does not revoke persisted grants. On upgraded databases compare actual role grants with policy. Explicitly revoke and audit any confirmed excess grant through the authorized permission workflow. Test the three excluded roles with a prior grant and verify effective access after revocation. Preserve separately authorized grants from other roles and the platform break-glass behavior.

**Bounded staff reads.** For non-global callers, require `assessmentItemId`, `enrollmentId` or a `classroomId` and `semesterId` pair on GET `/student-scores`. Return the existing 403 when no authorized scope can be established. Document this intentional restriction for previously unfiltered or broadly filtered staff callers. Global readers keep paginated access without a filter. Preserve unfiltered own reads. Intersect all supplied filters. Never discard a conflicting filter or widen an empty scope.

- For an item or roster, resolve the stored assignment and verify ownership or supervision before loading pupils. For the roster keep the existing `assessmentItemId` request.
- For an enrollment, resolve its classroom and semester. Use the existing `list_teaching_assignments_by_classroom` lookup for that pair to identify eligible assignments. Restrict teachers to matching employee IDs. Verified supervisors may see the full class assignment set. Apply both enrollment and eligible assignment IDs to SQL rows and totals. An enrollment lookup alone never grants access to every subject.
- For a classroom and semester, constrain assignments and enrollment membership to that pair. Avoid enumerating every supervised classroom. Keep remote calls bounded per scope, without per-score lookups. Propagate dependency failures. Measure remote calls, query count and latency for both authorized and denied requests.

Test the [web callers](../../apps/assessment-web/docs/workflows.md#score-read-callers) with two subjects for one enrollment, two semesters, a teacher who also supervises another class and a global reader with no employee mapping. Check exact permitted rows and counts across pages, denial before roster disclosure, conflicting filters and identity dependency failures.

### Enforcement and access

- Resolve the assignment, enrollment, classroom and semester from authoritative records. Require the route permission and applicable resource scope. Cover a teacher's own and unrelated assignments, supervised corrections, an authorized global manager and an action-only permission. Denied requests must leave scores and attribution unchanged.
- Cover bulk, assigned grading, adjustments, imports, exam delivery and changes to calculation inputs. Preserve pending external deliveries for reconciliation. Never acknowledge a blocked grade as applied. Keep existing publication and withdrawal actions available under their own authorization.
- Serialize first publication, subsequent publication, withdrawal and grade changes by classroom and semester. Recheck publication state under the same transaction as the write, including when no card exists yet. Test both commit orders. If the edit commits first, publish fresh inputs or abort. If publication commits first, reject the edit. Keep remote calls outside the transaction.
- For an existing card, use a short transaction and read the non-deleted row by primary key with `SELECT ... FOR UPDATE`. Read publication state and active snapshot under the lock. A missing or deleted card returns 404. Decide whether to do nothing, repair, publish or withdraw from this locked state. Keep archive coverage and state changes in that transaction. Never interpret an unchanged row count alone as absence.
- A card lock serializes two requests for that card. It cannot serialize an edit for another enrollment or protect an absent card. Acquire the shared classroom and semester guard first across all affected writers, then lock affected cards in stable ID order. Revalidate preloaded inputs and abort on changes. Test two different cards and a grade edit in the same class as well as duplicate requests for one card. The existing assignment-scoped locks cannot cover this invariant.
- Verify the full roster across pages. A changed roster, transferred pupil or changed submission must never silently alter the ranking population for an already locked class. Verify against the original scope before subsequent publication. On unresolved drift preserve published cards and require reconciliation. Check that a transfer cannot accidentally release the lock.
- Preserve the existing immutability regression test when its fixture injects a later submission. Add a separate test through the public write path to prove the lock rejects that change. A test fixture that bypasses the writer does not define an allowed workflow.

### Attendance policy

`modules/attendance/access.rs` decides. Attendance is kept per class and day, so the homeroom teacher records it. The base permissions `attendances.read` and `attendances.manage` open the endpoints, and the scope below says for which classes.

| Additional authority                      | Read                       | Record                      |
| ----------------------------------------- | -------------------------- | --------------------------- |
| `attendances.read-all`                    | Every class                | Nothing by itself           |
| `attendances.manage-all`                  | Nothing by itself          | Every class                 |
| Verified supervision of the class         | The class in that semester | The class in that semester  |
| Verified teaching assignment in the class | The class in that semester | Nothing                     |
| None                                      | 403 `CLASS_TEACHERS_ONLY`  | 403 `HOMEROOM_TEACHER_ONLY` |

A caller without `attendances.read-all` names a `classroomId` with a `semesterId`, or an `enrollmentId`. One class outside the scope refuses the whole request. GET `/attendances/classrooms` lists the classes of the caller, with `canManage`, and the pages offer only those. When a homeroom teacher is away, someone with `attendances.manage-all` records.

### Frozen publication scope

**Decision.** Add nullable UUID columns `report_cards.classroom_id` and `report_cards.semester_id` in a new additive migration. These columns hold only the active publication scope, frozen until withdrawal. The append-only archive retains historical scope after withdrawal and republication. Leave both null on drafts. Never populate them in `upsert_draft_tx` or refresh them during draft calculations. Resolve the authoritative pair for each new publication outside the transaction. Verify the enrollment, assignment, roster and requested scope agree. Persist both IDs together with the active snapshot, archive coverage and published state in one transaction. A retry or repair must preserve the established scope. A repair of unknown scope requires verified historical evidence.

**Serialization.** Use a common transaction-scoped advisory lock keyed by the classroom and semester for every writer affecting the result, including first publication with no existing card. Use a distinct key namespace from assignment locks. Acquire class keys in deterministic order before assignment and card locks. After acquiring the guard, read publication state in a fresh statement and check the following predicate in the write transaction. A standalone predicate cannot serialize concurrent first publication. Abort on a changed local scope or stale source inputs. Local locking cannot serialize an enrollment transfer in Student Service. Resolve remote facts before taking locks and reconcile after commit.

```sql
NOT EXISTS (
    SELECT 1
    FROM report_cards
    WHERE classroom_id = $1 AND semester_id = $2
      AND is_published = TRUE AND deleted_at IS NULL
)
```

Use the following partial index for the active publication predicate. Verify the plan on representative data. An index-only scan is not guaranteed.

```sql
CREATE INDEX report_cards_published_scope_idx
    ON report_cards (classroom_id, semester_id)
    WHERE is_published = TRUE AND deleted_at IS NULL;
```

The unique enrollment key serves a different lookup. Remove the capped `list_by_classroom` request only where used exclusively for lock detection. Keep authorization, membership checks and full publication roster loading. Verify the removed call with request counts. Other writes must never infer unlock from a targeted enrollment list.

**Mandatory scope parity.** Every writer passes the verified classroom and semester to `write_scores_tx`. A check on single enrollment IDs is forbidden, because one published card locks the whole class for the semester.

Publish A and leave B unpublished in the same classroom and semester. With otherwise authorized requests, assert 409 `CLASSROOM_LOCKED` on both bulk routes for B. Verify original values, attribution, deletion state and history. Repeat after publishing via each class action. Race a write for B against A's publication in both commit orders. Check independent semesters and classes remain editable.

**Lookup budget by route.** The local predicate starts with a verified classroom and semester. It cannot resolve an enrollment ID by itself.

| Operation                  | Resolve the pair before locking                                                                                   |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Bulk and assignment writes | Reuse the verified assignment pair. Remove only the separate lock-only roster call after cutover.                 |
| Enrollment-only staff list | Resolve the enrollment and applicable assignment set as described in the read policy. No write guard is involved. |

Test remote call counts with retained routes and after retirement. Fail closed on missing, inactive or inconsistent evidence. Do not claim a universal reduction in HTTP calls.

**Withdrawal and transfer.** Authorize withdrawal against the frozen pair. Recheck it under the guard and card lock. Select bulk withdrawal and homeroom unlock targets by frozen pair, including pupils who have left. Exclude incoming pupils' publications from other classes. Verify archive coverage before clearing active scope, snapshot, average and rank atomically. Preserve archived scope. A later publication resolves the pair anew. Never retag a published row or count a foreign publication as already published for the destination. The unique enrollment key prevents a second active card for that enrollment. Require withdrawal or authorized reconciliation before publishing it in another scope.

**Atomic withdrawal.** In one transaction acquire the class guard and card locks, verify exact archive coverage for every outgoing snapshot, then change `is_published`, clear `print_snapshot`, `classroom_id`, `semester_id`, `total_average` and `rank` and commit once. Apply this to individual, class and homeroom withdrawal. Missing evidence or a failure at any step rolls back the entire set. Inject failure after verification and again after the first update. Verify original active scope, snapshots, ranks and lock survive. Post-commit audit delivery stays outside the transaction.

**Read consistency.** Classroom status in homeroom, final scores and cocurricular reads uses the same frozen pair even for an empty current roster. Individual roster status remains restricted to authorized current pupils. Never expose another class's snapshot or return a foreign publication as a valid local report. Check roster drift before official output. Keep class lock state independent of whether every current pupil is published.

**Post-commit reconciliation.** Assessment wires `HttpEnrollmentLookup` to Student Service in `src/main.rs`. Academic Service supplies the classroom registry and supervision. `EnrollmentSummary` exposes no enrollment revision. The active pair records the scope verified for the publication decision. It cannot prove the order of commits across services.

Include newly published cards in the next authorized inventory pass. Read active publications in bounded batches and use the existing `EnrollmentLookupPort::list_by_ids` outside transactions. Compare enrollment ID, classroom and semester by ID. Keep restricted review results tied to the observed publication. Recheck local state before acting so a withdrawal or republication cannot inherit a stale finding. A mismatch warrants review whether transfer occurred before the read, during publication or after commit. A later match cannot rule out an intervening transfer.

Student Service returns only active enrollments from `/student-enrollments/by-ids`. Classify absent IDs separately from scope mismatches. Record failed or incomplete batches as unverified and retry them. Never infer a transfer, rewrite publication scope, move a lock, unpublish or erase evidence from a comparison alone. A failed check cannot reverse the committed response. Use verified historical evidence and authorized reconciliation to resolve disputed cases.

**Mandatory rollout order.**

1. Add nullable columns and the partial index. Keep the existing HTTP-based lock check. Do not populate old scope from current enrollment in the migration.
2. Deploy every publisher and withdrawal path with active scope and archive support. During transition honor both known frozen locks and the legacy check. Neither a missing scope nor an empty current roster proves a class is unlocked. Block writes where scope cannot be safely established.
3. Inventory all active legacy publications including missing or unreadable snapshots. Establish both IDs from evidence at publication time. Current enrollment and display labels alone are insufficient. Reconcile under lock with authorization and audit. Preserve unknowns for review.
4. Drain old writers, repeat the inventory and verify zero unresolved historical scopes, no missing pairs on active publications and no scope on drafts. Enforce these state constraints. Verify transfers, withdrawals and both lock paths. Any unresolved scope or incomplete inventory blocks cutover.
5. Only then switch to local lock checks and remove HTTP lookups used solely for locking. Retain roster loading for publication, authorization and reconciliation. Roll back only to a scope-aware version that preserves frozen locks and archive evidence.

**Regression cases.** Move a pupil from A to B before first publication and verify only B locks. Repeat after publication in A, including an empty A roster. A remains locked and B remains unlocked absent its own publication. B cannot withdraw A's card. A can withdraw it through either class action. Test a second published pupil, an independent semester, failed archive insertion, concurrent grade edits in both commit orders and republication after withdrawal. Repeat with a transfer between the remote read and publication commit, a stale remote response, an absent enrollment, an unavailable batch and a withdrawal during reconciliation. Test that a legacy null-scope publication prevents local-only cutover. Assert that bulk counts reflect actual affected rows and never report more withdrawals than the reported target population.

### Publication archive

**Decision A.** Keep an append-only archive of distinct published report card snapshots. This policy covers individual and class publication and homeroom locking. Draft saves, previews, printing and failed publications create no archive entries. Preserve every existing user action. Add no archive endpoint or UI.

1. Resolve the enrollment and semester before the transaction. The current card table stores only the enrollment ID for this relationship. Capture the semester and classroom alongside the archived record so a later transfer cannot move the history.
2. Under the classroom and semester lock, validate the source versions and publication state. Create one snapshot for each eligible card. Insert or reuse its archived content and write the identical JSONB value to the active card, with subjects, average, rank and published status in the same transaction. Reject a missing or invalid snapshot. Roll back every change in the eligible set on failure.
3. Deduplicate by exact JSONB equality within `(enrollment_id, semester_id, classroom_id)` across all previous publications. Array order matters. Compare the stored payload before any print-time decoration. Search only that scope under the shared writer lock. Require matching frozen classroom identity before reusing identical content. Identical JSON in a different classroom must retain distinct publication evidence. Never overwrite original attribution. A changed payload appends one entry. Never deduplicate across pupils or semesters.
4. On withdrawal, retain all archived versions, set `is_published = FALSE` and clear the active `print_snapshot`, `classroom_id` and `semester_id`. Verify coverage of the outgoing snapshot before clearing it. For cards already published before rollout, reconcile existing snapshots into the archive first. Flag missing history for review. Never reconstruct an old publication from today's scores. Keep the class locked if any published card remains.
5. Both withdrawal paths in `report_cards/repo/commands_publish.rs` currently leave stored averages and ranks untouched. Invalidate withdrawn draft results in the same transaction and recalculate from the full roster before returning them as current. Keep unaffected published cards frozen. Apply the same stale-data rule after subsequent edits.

Use a dedicated additive table with an immutable ID, source card, enrollment, semester, classroom, snapshot, actor and publication time. Index the enrollment and semester lookup. Prevent application updates, deletion and cascading history loss. Preserve normal audit events for each real publication and withdrawal, including repeated publication of identical content. Reference the archive ID in restricted audit metadata. Existing post-commit audit is best effort. Snapshot preservation must succeed independently of that audit sink.

Allow dispute retrieval only through an authorized, recorded, read-only query scoped to the pupil and semester. `strip_personal_data` removes the nested personal data. The snapshot still contains the student's name, NIS, possible NISN and grades. Restrict backup, restore and query access accordingly. A snapshot establishes published content. It cannot establish printing, delivery to a parent or the exact appearance of a page rendered with separate school settings and biodata.

Keep the archive lookup for content reuse and coverage private to the publication transaction. Expose no `pub(crate)` archive reader. Return only the required archive identity or coverage result to the writer. Keep archive payloads out of list, detail, decoration, print, export and student read paths. Test that a withdrawn snapshot cannot reappear through any of them. A repeated publication of identical content reuses a row. It may leave no new archive evidence of a transition. Recovery and investigation must account for gaps in best-effort audit records.

For sizing, 32 pupils in 12 classes over two semesters yield 768 initial publications per year at full coverage. Each distinct correction can add another version. Measure representative JSONB values and total table, index and backup growth on disposable data before setting storage limits. This estimate is independent of the 4 GB RAM target.

### Individual publication intent

**Decision.** Replace the bodyless toggle on `PATCH /student-report-cards/{id}/publish` with one required boolean, `targetPublished`. Capture the desired state once from the selected action. True publishes and false withdraws. Reject a missing body, an omitted field, null or a non-boolean without performing a transition. Never infer intent from the current server state. Preserve the successful response shape and the existing read DTOs.

**Decision.** An authorized request for an already complete state succeeds with HTTP 200 and the current card. A no-op performs zero application writes. Do not regenerate a draft, update timestamps, insert archive rows, emit audit events or enqueue work. Preserve 401, 403 and 404 behavior. A missing average when publishing remains a 400 prerequisite failure. Add no 409 or new conflict code for repeated publication or withdrawal. Existing conflicts for editing or regenerating published cards remain unchanged.

| Current state                                                                                                           | Target | Result                                                                                                                                                          |
| ----------------------------------------------------------------------------------------------------------------------- | ------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Draft with no calculable average                                                                                        | true   | Return 400. No publication, archive entry or new class lock.                                                                                                    |
| Eligible draft                                                                                                          | true   | Require `is_published = FALSE`. Publish a valid active snapshot and ensure archive coverage atomically. Audit the transition and return 200.                    |
| Published with valid active snapshot and identical archive content for the enrollment and frozen classroom and semester | true   | Return 200 without writes. Do not compare against today's live scores.                                                                                          |
| Published with valid active snapshot but missing matching archive content                                               | true   | Archive that exact JSONB under the writer lock, retain the active values, audit the repair and return 200.                                                      |
| Published with missing active snapshot and proven original content                                                      | true   | Restore the verified publication content and ensure matching archive coverage in one transaction. Audit the repair and return 200 only after both are complete. |
| Published with no verifiable original or an unreadable active snapshot                                                  | true   | Block automatic reconstruction, retain the lock and require authorized review. No successful no-op or silent replacement.                                       |
| Published                                                                                                               | false  | Require `is_published = TRUE`. Verify outgoing archive coverage, clear the active snapshot, preserve history and audit the transition. Return 200.              |
| Draft with null active snapshot                                                                                         | false  | Return 200 without writes. Leave the archive untouched.                                                                                                         |

Read authoritative state and check scope before choosing the branch. The ordinary `report_cards/repo/queries.rs` card read omits the active snapshot. Use a private transaction-scoped completeness check, including exact archive coverage, without widening the response DTO. An unrelated older version is insufficient. A draft with a residual snapshot or a malformed published snapshot requires reconciliation. Never discard the only copy.

Serialize competing writes using the classroom and semester lock. Re-read before acting. Require the expected state predicate for each transition. A zero-row conditional update alone cannot establish success. Discard tentative changes, recheck authorized state and return the unchanged card only if the requested state is complete. Two concurrent requests for the same target must have one effect. Run post-commit audit only for the winning transition or repair.

**Legacy recovery boundary.** Restore only the exact archived payload proven to belong to the active publication. Archive insertion order cannot establish that identity because republishing older content can reuse an earlier row. When neither copy is verifiable, [historical review](#unavailable-published-reports) is required. Never generate a replacement from current scores. Record the repair actor and time separately from any known original publication metadata. Roll back all partial writes on failure. Keep the normal web, list and print readers isolated from the archive.

**Bulk and homeroom.** The existing publish, unpublish, lock and unlock paths already encode direction. Keep their request shapes unchanged. Preserve skipping published cards and selecting only published rows for withdrawal. Check effects under concurrent dispatch too. Current bulk publication selects targets before its write transaction and the final update lacks a published-state predicate. A sequential skip alone cannot guarantee one effect under concurrency. Keep the classroom lock, archive and withdrawal invariants on these paths.

**Compatibility.** Reconcile the existing contract inventory first. Change the individual request and document its failure responses. Update the Rust handler, tests, OpenAPI, generated client and web consumer together. Old bodyless callers must fail without writes. Prevent an older toggle server from accepting an intent-aware client before switching the client. No new operation is required.

**Deferred.** Exclude `expectedRevision`, `publicationRevision`, publication version columns and revision-related read-response changes from this phase. The separate roster status field remains in scope. Draft recalculation changes `updated_at`, so it cannot serve as a publication revision. The reason for deferral is the storage and shared read-contract impact while the 70-path, 91-operation inventory differs from the 69-path, 90-operation assertions. Reopen this decision when that discrepancy is reconciled, before finalizing the next DTO regeneration.

Manual actions can arrive minutes later or after navigation. A delayed publish after a legitimate withdrawal can republish, and a delayed withdrawal can remove a newer publication. A 200 no-op covers a repeated intent only while the requested state still holds. Archived content supports recovery but cannot prevent or reliably detect these reversals. No short retry window is assumed.

### Unavailable published reports

**Decision A.** Block automatic reconstruction and official output when a published snapshot is missing or unreadable. Retain the published flag, original evidence and class lock. An unresolved card cannot produce a successful publication repair, a live replacement labeled official, a draft substitute or a silent omission. This is an intentional change to the failure behavior of print and detail. Valid reports retain the existing design, labels and actions.

| Read state after authorization                                                                           | Required behavior                                                                                                                                                                      |
| -------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| No published, non-deleted card for this enrollment                                                       | Preserve the existing draft rules. A failed lookup cannot establish this state.                                                                                                        |
| Published with a valid, matching active snapshot                                                         | Use frozen academic content and the existing live personal data merge. A missing archive copy requires coverage repair on the write path. Reading alone must never repair it.          |
| Published with SQL NULL, JSON null, incompatible types, absent required fields or an enrollment mismatch | Return an explicit unavailable result through the error envelope. Do not return live grades, attendance or default empty sections as published data.                                   |
| Unreadable active snapshot with possible archive evidence                                                | Keep the read blocked. An authorized reconciliation must establish the correct publication before restoring the active copy. Keep the original invalid payload as restricted evidence. |

**Structural validation.** Require full Rust validation for inventory, publication, repair, detail and print. Document each supported snapshot shape with fixtures, including unversioned historical records. Validate the full object before projecting sections or applying defaults. Require the keys, types, nullability and nested structures defined by that shape and match `enrollmentId` to the card. Reject unknown shapes. Allow legitimate empty arrays, omitted stripped personal data and compatible extra fields. Apply historical defaults only where documented. The current `ReportCardSnapshotSections` accepts empty and unrelated objects through `#[serde(default)]`. A known field of the wrong type can fail and disappear through `.ok()`. Neither outcome establishes validity.

**Print.** Both print routes reach `report_card_formats/use_cases.rs` and `services/assessment-service/src/shared/report_card_builder/snapshots.rs`. Remove the fallback that sets `is_draft = false` on a live row when a published snapshot is absent or cannot be decoded. Validate the requested enrollment set before returning a printable response. Do not query the archive from the print path. Preserve supported historical payloads with documented optional defaults and verify them with fixtures.

**Detail.** Check staff and student reads through `report_cards/use_cases/detail.rs`, `report_cards/repo/snapshot.rs` and `report_cards/dtos.rs`. The existing partial decoder collapses errors into absence and permits default sections. Verify the full published payload before extracting sections. Use the same validity criteria as print. Read publication state and its matching snapshot consistently across concurrent withdrawal. Keep authorization, ownership and existing 404 handling ahead of integrity diagnostics.

**Class print decision A.** If one requested published card is invalid, fail that entire class print request before rendering any page. Keep separate requests for unaffected pupils available. Do not skip a pupil or mark the class complete. Close the pending print tab and use the existing error presentation to show “Rapor belum tersedia. Data terbit perlu ditinjau.” Use a stable error code such as `REPORT_CARD_SNAPSHOT_UNAVAILABLE` with no pupil identifiers or raw payload. Confirm the precise error mapping for affected reads before changing the contract. Blocking official output alone needs no new success field or archive endpoint.

**Roster identification.** After reconciling the contract inventory, include one optional field on `HomeroomStudentDto` in the next contract and client regeneration. The proposed name is `reportCardStatus`. An absent field means unknown. Limit disclosure to the authorized classroom and semester. Never expose snapshot content or archive metadata.

**SQL screening.** In `homeroom_data.rs::load_homeroom_students` replace only the scalar `is_classroom_locked` call with one projection of enrollment ID and status for non-deleted published cards in the authorized roster. Return a scalar `isLocked` for the frozen classroom and semester alongside authorized pupil statuses in the same database round trip. Include invalid publications and former pupils in the lock check even when there are zero current pupils. Other callers need only the scoped scalar check. Map results by enrollment ID after a successful query. Propagate lookup errors.

| Roster status       | Meaning                                                                        |
| ------------------- | ------------------------------------------------------------------------------ |
| `NO_PUBLISHED_CARD` | No matching active publication, including an unpublished or soft-deleted card. |
| `REVIEW_REQUIRED`   | A published card fails the structural screen.                                  |
| `PUBLISHED_READY`   | A published card passes the screen. Full validation remains mandatory.         |

Use a positive SQL readiness check. Require a JSON object, required keys (`?&`) and expected top-level types and nullability for a supported shape, plus a matching `enrollmentId`. A missing or JSON-null ID must fail. Use a null-safe comparison against the stored enrollment identity. Reject malformed IDs without aborting the batch. Treat SQL NULL and every indeterminate check as review required for published cards.

The screen and the full Rust validator share one definition of supported shapes. SQL checks the inexpensive structural subset. Rust also validates nested content and remains authoritative. Revalidate on each official request even after a ready result. Never use the screen for publication, recovery or inventory decisions.

Keep zero additional database round trips, zero snapshot transfer to Rust and zero Rust snapshot decodes on the roster path. The current `EXISTS` can stop at the first match. Screening examines every published match. Benchmark only the GET roster projection for this change. Compare both consumers against the baseline on the same empty, partially published and fully published 32-pupil rosters. Measure query count, database time, buffers, bytes returned and request latency under the one-vCPU budget.

**Inventory before enforcement.** Run an authorized read-only inventory before enabling the block. Count non-deleted published cards by classroom and semester. Separate missing snapshots, unreadable payloads, identity mismatches and valid snapshots. Track archive coverage independently where available. Use the actual supported decoder as well as SQL null checks. Reconcile the totals, estimate affected class print requests and keep record-level evidence restricted. A failed inventory is not evidence of zero affected cards.

For unresolved records, identify the authorized reviewer and original evidence. Never infer the original from the latest archive row, current roster or today's grades. Require an audited decision before recovery. If evidence remains insufficient, keep the card unavailable. Recheck after reconciliation and immediately before enabling enforcement. Preserve the block during recovery and avoid rollback to a reader that silently substitutes live grades.

### Publication regression cases

- Extend `publish_unpublish_lifecycle_snapshots_and_safe_audit` as an intentional change in durable behavior. Read and retain the actual active JSONB immediately after publication. Assert an identical archive row already exists. Keep the existing assertion that the active snapshot is null after withdrawal. Verify the archived value remains unchanged and student reads exclude it.
- Publish X, withdraw, publish X again, then withdraw and publish Y. Expect two archived payloads. Return to X and still expect two. Exercise two simultaneous attempts, identical content in another semester or another classroom, and failure between archive insertion and active update.
- Lose the response after publication and repeat the same explicit intent before any intervening transition. Expect 200 both times, one publication, one archive entry and no withdrawal. Repeat for withdrawal. Assert unchanged timestamps and zero additional card, subject, archive and audit writes. Include duplicate concurrent requests, a false boolean, missing and malformed bodies, a missing average and unauthorized callers.
- Seed a published card with only the active snapshot, then one with only proven archived content. Repair each, verify identical active and archived JSONB and one repair audit attempt, then repeat for a 200 no-op. Test a wrong-semester archive row, multiple unrelated old versions, missing evidence and failure between repair steps. Never accept an incomplete result as success.
- Characterize a delayed manual action after the opposite transition separately as a known limitation until stale-intent protection is implemented.
- Withdraw a class of 32 through both class and homeroom paths on separate fixtures. Verify all active snapshots clear, every archive survives, and stale ranks cannot be displayed after correction. Force one failure and expect no partial withdrawal. Verify the same class in another semester remains unchanged.
- Test SQL NULL, JSON null, `{}`, an unrelated object, a missing required key, `classSize: "32"`, malformed nested entries, a mismatched enrollment and a compatible older snapshot. Give live scores and attendance distinctive values. Assert that none leak into an unavailable published result. Exercise individual and mixed-class print, staff detail and student detail. Preserve denied-access responses. Verify no writes, audit transition or implicit unlock on failed reads.
- Feed the same fixtures to the actual PostgreSQL projection and Rust validator. Require identical verdicts for the shared checks, including invalid top-level types, null identity, missing keys and supported historical shapes. A valid Rust fixture must never fail the screen. Include a malformed nested entry that passes screening and fails full validation. Assert that official output remains blocked.
- With one invalid publication among 32 pupils, return no class print output. Verify the other 31 remain individually printable. An invalid publication alone must keep the class locked.
- Verify all three roster states together, a missing field from an older server and a stale ready result followed by an invalid snapshot at print time. Confirm a supported snapshot with empty sections, stripped personal data and an extra key remains available.
- Delay the first publication while a second request targets the same card. Verify one transition and one archive entry. Race publication of pupil A against an edit for pupil B with no generated card. Verify both commit orders and independent progress in another semester.

### Effective score semantics

**Item-level rule only.** For a live eligible item, use the adjustment when present, otherwise the source. Two absent values yield no score. Zero is a score in either field. At subject level, `shared/grading_group.rs` separates the dedicated override item and `shared/grading.rs::calculate_subject_score` selects it before weighting. Keep frozen publications independent of current calculations. No new current-value column is needed.

Before changing writers, characterize the five readers against independent expected results. Use one shared Rust function for `assessment/use_cases/decorate_scores.rs`, `dashboards/use_cases/my_student.rs`, `homeroom/repo/scores.rs` and `shared/grading_query_live.rs`. Have `rdm/repo/mod.rs::find_scores_for_items` select both nullable values and call the same function while constructing its existing map. Preserve the batched query, deleted-row exclusion and omission of absent scores. Verify identical effective results and query count for this bounded export. Reserve dedicated comparisons for [RDM push status](#rdm-status-performance) and the shared [homeroom roster projection](#unavailable-published-reports). Revisit export profiling if row counts or resource measurements show a regression.

| Source | Adjustment | Expected effective score     |
| ------ | ---------- | ---------------------------- |
| absent | absent     | absent                       |
| 0      | absent     | 0                            |
| absent | 82         | 82                           |
| 78     | 0          | 0                            |
| 78     | 82         | 82                           |
| 78     | 78         | 78 with an active adjustment |

**Intentional wire compatibility.** The two meanings of `score` are deliberate and specific to the DTO. Changing either meaning requires a compatibility review. Keep `StudentScoreDto.score` effective on list, own reads and retained individual responses. Keep `StudentScoreRosterItemDto.score` as the source and `adjustedScore` as the nullable override. Document both meanings in the contract and test them together. Never reconstruct the source, adjustment state or revocation from the effective value or correction actor. The list is a current result, not an edit history. Use the authorized roster for editing. Do not expose additional grade history or staff metadata to `/student-scores/me`. Defer a separate staff list projection with explicit source and adjustment fields until a supported caller requires it.

**Attribution.** Keep `corrected_by_id` and `corrected_at` as the actor and time of the last actual change made through a supervised correction or the homeroom manual-final workflow. This describes one kind of intervention on the row. It does not identify the author of the current effective value. Include supervised note changes and explicit clears. Preserve the pair on ordinary owner writes, source updates and no-ops. Record the acting user even when a global manager performs the manual-final operation. The teaching branch for a dual-role user remains an owner write. Only `adjusted_by_id` and `adjusted_at` describe authorship of the current adjustment. Clear them with the adjustment. Keep the existing attribution assertions in `assessment_http_tests.rs`.

**Inventory before enforcement.** Count active and deleted rows by final-override flag, exam linkage, presence of source and adjustment, and completeness of both actor/time pairs. Flag incomplete pairs, orphaned adjustment metadata, unattributed adjustments and unexpected adjustments on final overrides for review. A teacher adjustment without supervision metadata and a manual final without an adjustment can both be valid. Neither mismatch alone proves damage. Reconcile unknown in-place edits from restricted evidence and never fabricate historical actors or clear events.

**Required durable history.** Add one append-only table in Assessment for authorized manual changes and score lifecycle events. Record event ID, internal score ID, actor, time, operation and changed field names. Include adjustment set, replacement and clear, supervised changes, manual finals, deletion and recovery. Record one event per actual row transition even when multiple fields change together. Exclude grade values, note content and pupil identifiers. Restrict access and establish retention before rollout. No new public reader.

Append history in the score transaction. Failure rolls back the mutation and its batch. A denied change, equivalent retry, reverted draft or clear of an already absent adjustment adds no transition. Verify concurrent clears yield one event. The local event is the authoritative record. Keep supplementary central audit notification via `service_kit::audit_log::audit` after commit under the [backend standard](backend.md). Its HTTP failure cannot undo the mutation or erase local evidence. Test both failure modes. For records predating coverage, missing evidence means unknown history.

### Score ownership and deletion

**Decision.** An authorized manual correction remains effective until explicitly changed or cleared by an authorized caller. A newer accepted exam result can advance the source value without replacing the manual decision. Apply the publication lock and session precedence rules first. Never compare a teacher's edit timestamp to the exam delivery time to decide authority.

**Example.** Start with source 74, adjustment 82 and a note. Accept a newer source 78. The displayed effective score remains 82. Replaying 74 or 78 changes no attribution or timestamps. Explicitly clearing the adjustment reveals 78. Verify the same effective value in score reads, grading, submissions and RDM exports for the same inputs. Published reports remain frozen.

**Storage boundary.** `adjusted_score` carries a separate value with `adjusted_by_id` and `adjusted_at`. The [intervention metadata](#effective-score-semantics) cannot recover a manual value after `score` is overwritten. For mapped exam items keep source changes in the source field and route manual score changes to the adjustment field. Never treat a note alone as a numeric override. Inventory legacy corrections before changing mappings. Where an older in-place correction cannot be distinguished from a source value, preserve it and require reconciliation before replacement. Do not infer an override solely from a non-null actor.

| Writer in Assessment             | Required behavior on an existing row                                                                                                                                                                              |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `assessment/score_writer`        | Apply only permitted field changes. A missing correction actor never clears existing supervision metadata. Change both correction fields together on an actual supervised correction.                             |
| `assessment/repo/adjustments.rs` | Test both upserts. Source import preserves manual corrections and notes. Adjustment saves change only the selected adjustment and its author and time. An explicit authorized clear removes that triple together. |
| `homeroom/repo/scores_write.rs`  | Target the dedicated `is_final_override` item only. Never erase a different adjustment as a side effect. Apply the [manual final policy](#manual-final-policy) to sets, replacements and clears.                  |
| `rdm/repo/import_write.rs`       | Preserve supervision and adjustment data. The current import clears correction metadata but leaves adjustment columns intact. Do not replace a protected manual value or take over an exam-owned source.          |
| `shared/exam_sync.rs`            | Update only the winning source and its provenance. Preserve corrections, adjustments, notes and their authors and times, including on a later valid revision.                                                     |

**Database guards before client changes.** Apply conditional assignments in the mutation itself. Omission, equal values and replay preserve attribution and change times. Protect both value and attribution against writes from another source. Never present the last intervention actor as the author of a replacement value. Refuse an ambiguous replacement rather than retaining a misleading attribution. Compare stored and proposed fields under the transaction. Avoid creating empty rows when clearing an absent adjustment.

**Deletion decision.** A soft-deleted score stays deleted across all six upserts in the five files above. Guard conflict updates with `student_scores.deleted_at IS NULL`. Never reset deletion in a routine save, exam delivery or import. Distinguish a blocked row from an unchanged active row. Check affected rows before reporting counts or acknowledging delivery. Roll back a blocked batch and retain external delivery evidence for authorized reconciliation. Do not acknowledge an unapplied grade as applied. Define caller-visible failure and retry handling before enforcement.

Only an explicit authorized recovery may restore a deleted score. Check scope, publication state and the deleted row under lock. Audit deletion and recovery with actor, operation, record reference and outcome, excluding grades, notes and pupil details. `score_writer` refuses a new value for a deleted score from every source. Do not introduce an implicit restore or a new endpoint in this step.

**Regression coverage.** Run each upsert against an active corrected row, a replay and a deleted pair. Inspect values, both attribution pairs, timestamps, note, deletion marker, returned counts and receipt outcome. Include zero, a note-only edit, an adjustment-only clear, a concurrent delete and a blocked row among valid siblings. Test the dedicated final item separately from normal exam items. Verify retained individual routes cannot bypass these invariants. Record the intentional change to the restore scenario in `assessment_http_tests.rs` and retain independent tests for authorized recovery.

### Manual final policy

Saving a manual subject final never authorizes revocation of an item adjustment. The dedicated `is_final_override` item controls the subject result while a manual final exists. Item adjustments remain active inputs to the calculated result. Clearing the manual final restores the calculation using the current item values and adjustments. Follow `shared/grading_group.rs` and `shared/grading.rs::calculate_subject_score` for the two stages.

The manual PUT requires `student-scores.update` plus assignment ownership or global score management under `homeroom/access.rs::assert_may_write_subject`. Supervision alone grants no manual-final write. The intervention actor is the actual caller. Preserve classroom and semester checks, publication locking and the existing authorization boundary.

- Write only the dedicated item's source and intervention metadata on a real transition. Never assign or clear `adjusted_score`, `adjusted_by_id` or `adjusted_at` here. Prevent general score writers from creating adjustments on dedicated final items.
- A pre-existing adjustment or inconsistent adjustment metadata on the targeted dedicated item requires review. Check under lock and guard the upsert. Preserve the row and roll back the submitted batch. Do not return 204 for a save masked by an existing adjustment. Return 409 `MANUAL_FINAL_REVIEW_REQUIRED` in the existing error envelope. Document this response on the manual PUT and verify [client conflict handling](../../apps/assessment-web/docs/workflows.md#assessment-failure-messages) before enforcement. Reconciliation must be authorized and audited.
- Omitted pupils and omitted score fields leave state unchanged. Only explicit `score: null` clears the manual final. The current `ManualScoreInput.score` uses a defaulted option, so distinguish omission at decoding before mutation. Zero sets a value. A clear on an absent final creates no item, score or event. Repeated equal saves leave attribution, timestamps and history unchanged.
- Test one ordinary item with source 78 and adjustment 82 as the sole weighted input. Set the manual final to 90, then clear it. Expect subject results 82, 90 and 82 with unchanged item attribution. Separately seed an adjustment on the dedicated final itself. Reject attempted replacement and clear, including a mixed batch with a valid sibling. Verify no partial changes or success events.

### Preserve corrections during concurrent grading

`student-score/composables/useStudentScoreGrading.ts:38–43,78–93` includes existing exam scores in a bulk save. `student-score/components/studentScoreInputColumns.ts:29–35` can preserve the original score while causing an untouched adjustment to serialize as null. The [patch decoder](../../crates/service-kit/src/patch.rs) distinguishes omission from clearing. In `assessment/repo/scores_bulk.rs:149–151,174–179` a clear removes the value, author and time.

1. Teacher A loads an exam score of 74 with no adjustment. Teacher B records 82 and a note. A edits a different pupil and saves.
2. Assert A's request omits the untouched row or fields. Re-read the database. Expect raw 74, adjusted 82, B's attribution, time and note unchanged. Test both permission paths. Characterize concurrent edits to the same field separately after scope enforcement, dirty-field saves and transactional publication checks.
3. Check intentional removal separately. Explicit null clears the selected correction under the proper permission. Zero is a value. An unchanged note must never be serialized as an unintended clear.

Exercise `useStudentScoreGrading.ts`, `useScoreAdjustments.ts` and `useFinalScores.ts` against their own loaded baselines. Verify unchanged, changed then reverted, note-only, adjustment-only and mixed pupil saves. On upsert preserve `corrected_by_id` and `corrected_at` together when the correction they describe is untouched. Check both the assigned and global paths, including a null actor argument. Verify intentional corrections update attribution together. Keep adjustment attribution independent.

**Deferred conflict contract.** Dirty fields cannot prevent two editors overwriting the same field. Before choosing a token, distinguish score writes from report-card recalculation. Never use `report_cards.updated_at` as a publication revision. If comparing timestamps, truncate incoming nanosecond values to PostgreSQL microsecond precision before persistence and comparison. Test a database round trip, two values in the same microsecond and a one-microsecond difference. Equal stored timestamps alone cannot distinguish every write.

**SQL control.** The current bulk upsert ran on PostgreSQL 16 temporary tables using the migration columns and unique key. From the same savepoint, clear mode 2 retained 74 and removed 82, author and timestamp. Unchanged mode 0 retained all four. This verifies database behavior. The two-user web sequence remains a regression case to run.

### Preserve authoritative scores and snapshots

| Risk                                     | Source trace                                                                                                                                                                                                           | Regression case                                                                                                                                                                                                              |
| ---------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Partial or stale exam delivery           | `exam_scores/use_cases.rs:29–41` stores before sync. `exam_scores/repo.rs:19–36` replaces the revision unconditionally. `services/assessment-service/src/shared/exam_sync.rs:136` references a missing item timestamp. | Fail item linking and check rollback. Deliver 68, newer 74, earlier 68 and a conflicting equal revision. Assert one accepted latest score and unchanged manual attribution.                                                  |
| Ambiguous adjustment                     | `exam_scores/repo.rs:166–168` selects the latest updated matching title. The web scope in `features/exam-score/composables/scoreFilterOptions.ts` omits event ID.                                                      | Use two same-title events in reverse update order. Require one explicit target and reject ambiguity.                                                                                                                         |
| Inconsistent publication                 | `report_cards/repo/commands_publish.rs:15,60` freezes the snapshot separately from calculation of the stored average and rank.                                                                                         | Compare detail, persisted card and printed snapshot for both publication orders using the mixed-subject fixture in the web inventory. Repeat with ties, a missing enrollment, a failed snapshot and a concurrent correction. |
| RDM destination                          | `rdm/gateway_http_ops.rs:33–42` uses login-page defaults. Local filtering alone cannot verify the authenticated remote semester.                                                                                       | With matching class names and a wrong or unreadable remote term, require zero external grade writes. Use mock sessions only.                                                                                                 |
| Warm account cache (deferred finding 17) | `rdm/composables/useRdmPush.ts:26–44` clears local account state on open and relies on a data change to refill it.                                                                                                     | Open twice on one mounted instance with an unchanged response. Verify the existing authorized action remains available and neither opening sends grades.                                                                     |

### RDM status performance

`rdm/use_cases/list_rdm_push_status.rs:42,62–63` uses snapshot membership. `services/assessment-service/src/shared/grading_query.rs:45–76` loads full submissions and rehydrates item names. Test a distinct assignment-ID projection only on this read path. Preserve full snapshots for export and sending.

The local SQL comparison used PostgreSQL 16 temporary tables with the submission indexes, 120 requested assignments, 100 with two submissions, 32 pupils and four items per submission. Each row included identifiers, original and effective scores, adjustment flag, note and item metadata. Both projections returned exactly the same 100 assignment IDs. Each binary COPY measurement repeated twice.

| Projection              |       Run 1 |       Run 2 |
| ----------------------- | ----------: | ----------: |
| Latest full submission  | 3,898,221 B | 3,898,221 B |
| Distinct assignment IDs |     2,221 B |     2,221 B |

These are result bytes for the selected SQL statement only. They exclude enrichment, HTTP, latency and host load. Keep the earlier audit's differently populated fixture separate. Before claiming a speedup, compare the full status response, all 120 membership flags, query count, memory, failures and latency using the [performance protocol](performance.md).

## Delivery dependencies

**Independent first work.** In `shared/exam_sync.rs::exam_item_for`, test linking an existing eligible unlinked item to a supplied event in PostgreSQL. Reproduce the invalid column error, remove only the nonexistent `assessment_items.updated_at` assignment and assert the original item ID, persisted event link, unchanged item count and idempotent replay. This needs no new column or wire change. Independently review the five baseline additions below. Neither task must wait for a decision on external clients.

**Storage inventory.** These are separate dependencies. Use additive migrations and preserve earlier data. Run each inventory and recovery rehearsal before activating its guards.

| Area          | Required change                                                                                                                                                                                                   | Activation dependency                                                                                                                                                           |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Identity      | Add `student-scores.read-all` and the four default grants together. This is catalog sync, not Assessment DDL.                                                                                                     | Verify upgraded and fresh roles before read enforcement.                                                                                                                        |
| Score history | Append-only score change events as defined in [effective score semantics](#effective-score-semantics).                                                                                                            | Verify atomic history and inventory ambiguous attributions before writer guards.                                                                                                |
| Publication   | Append-only snapshot archive with lookup index, nullable `report_cards.classroom_id` and `semester_id`, partial `report_cards_published_scope_idx`.                                                               | Follow the [frozen scope rollout](#frozen-publication-scope). Enforce paired active scope after verified reconciliation.                                                        |
| Exam receipt  | Nullable `exam_scores.schedule_id` and `makeup_of_id`, explicit pending mapping state, winning exam session reference on `student_scores` and an index on `exam_scores (enrollment_id, semester_id, subject_id)`. | Verify lineage and query plans. Keep unknown history unresolved. Require compatible receivers before producer rollout.                                                          |
| RDM batch     | Durable batch table keyed by batch ID with owner, semester, lifecycle, progress, timestamps and sanitized failure reason. Reuse existing `rdm_pushes.batch_id` and index.                                         | Commit the batch before 202. Keep lifecycle states on the batch. Preserve the existing per-assignment status constraint unless new assignment outcomes are explicitly required. |

**Learning summary permission decision.** Keep `student-scores.read-own` on GET `/student-report-cards/me/learning-summary`. It serves current learning sections for the authenticated pupil's active enrollment, independent of published cards. The five learning routes in `rapor/routes.ts` use that permission. Keep `report-cards.read-own` for own report list and detail. Test the two grants separately. A report-only token cannot read the learning summary. A score-only token can read its own live summary without acquiring own report access. Permission checks live in the handler and do not change the operation count.

**Baseline review.** The working OpenAPI document adds the following five operations to `03c3405`. No existing method/path pair disappeared or changed operation ID. Preserve these additions in the baseline. This review does not change the stale assertions or prove runtime authorization.

| Operation ID                 | Permission and scope                                                    | Success payload and consumer                  |
| ---------------------------- | ----------------------------------------------------------------------- | --------------------------------------------- |
| `handle_my_learning_summary` | `student-scores.read-own`, authenticated pupil                          | `MyLearningSummaryDto`, `reportCardApi.ts`    |
| `handle_submit_activity`     | `cocurricular-scores.manage`, activity classroom and semester           | `CocurricularDetailDto`, `cocurricularApi.ts` |
| `handle_submit_classroom`    | `cocurricular-scores.manage`, requested classroom and resolved semester | `CocurricularDetailDto`, `cocurricularApi.ts` |
| `handle_lock`                | `homeroom-records.manage`, authorized classroom and semester            | `ClassroomLockResultDto`, `homeroomApi.ts`    |
| `handle_unlock`              | `homeroom-records.manage`, authorized classroom and semester            | `ClassroomUnlockResultDto`, `homeroomApi.ts`  |

**Contract sequence.** Review exact method, path, operation ID, permission, schema and consumer differences at each checkpoint. Regenerate from Rust and validate the generated clients and contract assertions together. Do not edit generated files. Counts below assume no unrelated changes.

1. Reconcile 70/91 independently of removal. Relative to `03c3405`, review the student learning summary, cocurricular activity and classroom submissions, and homeroom lock and unlock. Revisit `expectedRevision` here. It remains deferred without a separate approval.
2. Group changes to existing operations in one regeneration at 70/91. Include individual `targetPublished`, optional `HomeroomStudentDto.reportCardStatus` and documented failure envelopes including manual-final review. Deploy the intent-aware server before the new client. Reject bodyless calls without writes. Confirm compatibility and rollback boundaries in mixed deployments. No added field or response changes the operation count.
3. Review and regenerate optional adjustment `eventId` and compatible exam receipt lineage with their consumers when ready. Existing paths and methods keep the count unchanged. Do not block assessment-only fixes on producer changes.
4. The three single score writes are retired; GET `/student-scores/{id}` remains.
5. A new batch status GET on a new path adds one path and one operation. From 69/87 expect 70/88, or from 70/91 expect 71/92. If retirement comes later, subtract one path and four operations from that actual baseline. Recheck the exact diff before changing assertions.

**Class print rollout.** Blocking invalid official output is independent of the optional status hint. Before planned class-wide activation verify the authorized operator can identify affected pupils through the restricted inventory, including nested failures missed by SQL. A DTO field alone does not display a row marker. Keep row presentation unchanged pending UI approval. If a status is missing or stale, fail closed on an invalid official read, show the existing error presentation and route diagnosis to authorized review. Never reinstate live substitution.

## Verification record and order

1. Resolve contract intent first. The live-document comparison passed. The contract has 70 paths and 91 unique operation IDs. All 670 local references resolved independently. The [schema test](../../services/assessment-service/tests/openapi_contract_tests.rs) expects 69 and 90. Since the committed baseline, five operations were added and none removed. Review the student learning summary, both cocurricular submission routes and both homeroom lock actions against intended permissions, schemas and consumers. Never approve a change solely by adjusting the counts.
2. Protect corrections, publication, receipt ordering and RDM destination before optimizing reads. Validate scope decisions before changing authority or classroom lock behavior.
3. Measure status projection, assignment loading, polling and bundle costs independently. Web validation passed 149 tests with two unexpected local 404 responses. See the web inventory for the six over-budget tests and build warnings.
4. The service run with `cargo nextest run -p assessment-service --no-fail-fast` executed 181 tests with 180 passes and the schema test failure. The full gate remains blocked. Repeat the focused tests and full gate after remediation. Browser rendering, live RDM, production load and a real multi-user session remain unverified.
