# Performance and capacity

Apply the checks for the affected path. Preserve observable behavior and permissions. A smaller payload, a faster query and a faster page are separate claims. Identify which one the evidence supports.

## Make the comparison repeatable

1. Define the operation, user, scope, expected output, limiting resource and rejection criterion before changing code. Record the revision and local changes, build mode, toolchain, hardware limits, database placement, data distribution, concurrency and cache state.
2. Use disposable data. Include empty, typical, largest supported and skewed cases. For paged reads include tied values and a match beyond page one. For interactive traffic include cold start, steady work, a burst and recovery.
3. Compare baseline and candidate under the same inputs. Alternate order across at least three paired runs for timing claims. Separate warm-up. Record sample size, spread, successful throughput, error and timeout counts. Report p50 and p95 with enough samples. For rare operations give individual durations. Include p99 only with sufficient observations.
4. Compare independently expected IDs, ordering, counts, totals, access scope and write effects. Include failed requests in the outcome. A faster failure, missing row or deferred cost cannot establish an improvement.
5. Report the measured difference in original units and the cost shifted to other requests, storage, memory or startup. If trial variability obscures the difference, record an inconclusive result. Keep the simpler path unless there is an independent correctness reason to change it.

## Measure at the boundary that changed

| Change | Collect | Reject or investigate |
|---|---|---|
| Web entry | Unique initial JS and preloads, raw and gzip level 6 bytes, required route chunks, CSS, fonts and total JS | A static re-export defeats a lazy route, or compulsory work moves into a second immediate request |
| Interaction | Requests per action, bytes, time to usable content, update count, main-thread work and retained resources after repeated open and close | Extra requests per row, stale records, repeated listeners, runaway DOM or retained files |
| API | Client dispatch through complete response, dependency time, payload size, active requests and queue wait | Nested retries, unbounded fan-out, timeouts hidden by lower successful latency |
| Database | Statements per operation, result bytes, execution plan, rows scanned and returned, buffers, sort spills, pool and lock wait | Repeated work per row, unnecessary snapshots, unstable ordering or new write contention |
| Job | Accepted, queued, active, succeeded, failed and unresolved counts, oldest age, peak memory and time to terminal status | Queue grows after the burst, accepted work disappears or replay duplicates a durable effect |

For entry budgets resolve the scripts and module preloads referenced by the production HTML. Count each local file once and compress each independently using `gzip -n -6 -c` to exclude filename and time metadata. Record the compressor version, artifact names, raw bytes and gzip bytes. Sum the compressed lengths. Keep different builds and compressors separate.

For browser-only evidence follow [UI verification](ui.md). A component test or build size does not measure actual rendering. For SQL comparisons record whether bytes cover database results, serialized HTTP or compressed traffic. Use execution analysis only on disposable fixtures when it would execute writes.

## Shared host trial

The planning envelope is 1 vCPU and 4 GB RAM. Confirm actual service replicas, database placement, proxy overhead and background work. Reserve capacity for the OS, monitoring, maintenance and recovery. Sum pool maxima across processes and replicas before increasing any pool. Fourteen pools of five could request 70 connections. This is an upper bound for that configuration.

The following are proposed investigation thresholds for healthy-network trials. They have no automatic CI enforcement. Preserve stricter existing feature requirements. A measured miss needs diagnosis and a repeat comparison before making a capacity claim.

| Workload | Initial threshold |
|---|---|
| Simple read, filtered list, dashboard data | p95 at most 150 ms, 300 ms and 1,000 ms respectively |
| Ordinary interactive write | p95 at most 500 ms |
| CBT answer save and final submission | p95 at most 300 ms and 1,000 ms respectively |
| Steady host load | 60-second average CPU at most 70% of one core and memory use at most 80% using total minus available |
| Initial web entry | Review above 200,000 gzip bytes or on an unexplained increase from the same app baseline |

For shared-host changes, run the load generator elsewhere. Exercise 100, 200 and 300 students with simultaneous entry, ten minutes of reading and editing, a proctor, reconnect and simultaneous submission. Repeat with five staff alternating directory and finance reads every ten seconds, one dashboard refresh every 30 seconds and a pending export. Record phase peaks separately from steady averages. Keep optional exports bounded so other apps remain usable during exams.

Stop on lost acknowledged work, duplicate business effects, incorrect scores, access violations or starvation of another workflow. Reconcile persisted effects before rerunning. For a new app or higher resource limits, compare the combined host before and after under the same mix. Keep a rollback path for the changed query, loader or concurrency limit.
