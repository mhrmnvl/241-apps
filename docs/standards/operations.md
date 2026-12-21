# Operational readiness and recovery

Use the affected sections before changing jobs, infrastructure, deployment, data or monitoring. Record the owner, compatibility window, success signal, stop condition and safe recovery action for each durable change.

## Jobs and external effects

- Give accepted work a durable identity, owner, scope and queryable outcome. Persist acceptance before responding asynchronously. Distinguish zero targets, partial completion, failure to discover targets and interruption. Enforce authorization on status reads and retries.
- Bound concurrency, queue depth, time in queue, per-attempt duration and total retry time. Apply backpressure before accepting work. Protect interactive writes from imports, exports and bulk jobs. Verify behavior when more than one process can run the job.
- Acknowledge only the revision actually processed. On restart, recover outstanding work from durable state. Reconcile ambiguous external effects before replay. Exercise a crash after the remote write and before local acknowledgement.

## Monitoring and incidents

| Signal | Investigation and first response |
|---|---|
| Rising p95, timeout rate or pool waits | Separate local processing, SQL, queue and dependency time. Reduce optional work and compare with the previous release. |
| Queue age grows or a job stops progressing | Check the last completed unit and owner. Hold automatic replay on uncertain effects. Reconcile against recorded outcomes. |
| Persisted totals diverge or accepted work disappears | Pause the affected writer. Preserve evidence, identify the affected interval and reconcile with authoritative records. |
| Cross-account or unauthorized data | Restrict the affected operation, isolate stale caches and preserve restricted audit evidence. Verify access boundaries before reopening. |

Use bounded labels such as operation, outcome and service. Avoid IDs, raw paths, query strings, payloads and free text as metric labels. Correlate restricted diagnostics with opaque request or job IDs. Exercise a synthetic failure and verify that an operator can identify the component and recovery step without private data.

## Migration and release

1. Map every reader, writer, background task, supported client and generated artifact. For data moves record source identities, target mapping, archive ownership, unresolved records, timestamps, units and attachment references.
2. Rehearse on a restored disposable copy with external effects disabled. Measure copy time, disk growth, lock waits, interruption and restart. Verify counts, identity sets, financial totals, immutable snapshots and file hashes. Test authorized retrieval and denied access to archived data.
3. Expand storage and compatible readers before enabling new writers. For a cutover establish one authoritative writer, capture late updates and deletes, and verify the final boundary. Use a validated frozen comparison if change tracking is incomplete. Destructive cleanup requires separate authorization.
4. Build off the production VPS. Retain the previous artifact, configuration, migration state and a verified restore point. Validate a non-library version change and multiple changed services without publishing. Compare the emitted contracts, generated packages and lockfile with the intended diff. Reject unrelated generated differences.
5. Deploy only the verified revision through the authorized release path. Check startup, readiness, permissions, critical reads and writes, queue health and shared host pressure. Compare the same workload and observe delayed jobs before widening exposure.

## Returning to service

Before new writes, revert only to a version compatible with the current schema. After new writes, fence affected writers and preserve the new records. Prefer forward repair when older code cannot interpret them. Returning to a previous store requires verified reverse replay and reconciliation of later transactions and external effects.

Restore encrypted backups, required keys and attachments in isolation. Verify data and access independently. Record measured recovery duration and the latest recoverable point against approved limits. A successful backup job alone cannot demonstrate recoverability. Record unresolved discrepancies and the decision owner before reopening writes.
