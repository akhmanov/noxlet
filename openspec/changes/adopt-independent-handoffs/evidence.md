# L10 · Autonomous company cycle with telemetry · 2026-12-29

Final checkout `just check` passed formatting, Clippy, 98 control-loop tests, 19 project tests and 37 strict OpenSpec validations. The isolated candidate includes three additional regressions from L05, L06 and L10.

## Procedure and rehearsal

The Founder approved adopting the L09 ready-pair rule and one isolated trial up to 36 launches and 3,300 seconds. [Operations](../../../.noxlet/company/OPERATIONS.md#one-wait-for-two-ready-checks), CEO, CPO, CTO and COO skills and the CTO role now distinguish ready pairs from dependent decisions. No automatic grouping or authority changes. The company rehearsal first failed at the new CTO verification assignment with `worker_exit` against the previous scripted adapter. After updating the fixture, `python3 scripts/rehearse-company.py` passed in the checkout and candidate: 24 acknowledged fixture launches, seven identities, one return after each pair. A blocking v1 review held acceptance despite a passing test; after the correction v2 passed both fresh checks. Denied delegation and stopped-writer rescue remained covered.

## Live controls and verdicts

macOS, OpenCode 2.5.1, working files at `356fe00`, schema 18. Pinned controller `6c4850a119718a2bed489835b4f4fadcc7c2f52441b93b8a051ea672f3f0ce88` outside the disposable checkout. Fresh project `c3ff2d47dfdc…`, one slot, depth two, 36 launches on one root, 300 s per launch. The operator applied L05/L06 locally, supplied an offline toolchain and fixture, checked all 13 routes and the empty queue, and assigned CEO t1/th1 with `strategic-planning` then `start --trace`. Baseline HEAD `3c118264bc82cc2e93248155485969d34a1f310a`, binary `083f80e1b5b97f16735de3e568b3496d2fe2195fd116032fc5c29de835880916`. Project tools ran as the same user. The mission specified failure triage, required checks and a COO operational review. The company chose the issue, patch, sequencing and allocation. No operator assistance during execution.

Checked job lineage, generation-local yield receipts, CLI results and independent verdicts:

- CEO t1/1 issued CPO discovery t2 and COO sizing t3, then yielded once. CPO t2/1 asked CTO and COO, yielding once for m1 and m2 (x4, x5). CEO selected [failed delivery sources](../../../.noxlet/backlog/locate-failed-deliveries.md) in r1.
- CTO t6 specified before assigning developer-1 t7. After inspecting the writer's result, t6/2 assigned separate read-only tester t8 and reviewer t9, then yielded once for both. Both passed the same candidate and CTO returned on generation 3. No rework or second verification round. The tester corrected an indentation assumption inside t8. CEO requested CPO evaluation t10 after technical disposition and COO review t11 after acceptance. These dependent steps stayed sequential.
- The [local product candidate and independent replay](../show-failed-delivery-sources/evidence.md#external-operator-closeout) passed. Two current failures were separately identifiable from verbose status, then only one after requeue. No product integration, push, release or change to the controlling binary. No measured human benefit.

## Accounting and next test

The [COO assessment](../../../.noxlet/backlog/l10-operations.md) covers 16 measured launches. Its totals and top three matched the operator's recomputation. Add COO t11 (224,313 ms) and CEO t1/5 (43,612 ms) for the final 18. The [attempts](l10/attempts.txt), [steps](l10/steps.txt) and [efficiency counters](l10/efficiency.json) reconcile each prompt, input, output and cache counter, step and tool count to `report --json`. The text files use spaces, `-` for no tools and `None` for missing values. Generation is local to the job; all jobs belong to t1. Two read events lacked output sizes and reported errors. No worker failure, retry, command refusal, pending decision or uncertain launch. Seven scheduled resumptions.

| Member | Model | Runs | Worker ms | Input / output tokens |
| --- | --- | ---: | ---: | ---: |
| CEO | Astra high | 5 | 268,297 | 189,486 / 4,760 |
| CPO | Astra high | 3 | 413,515 | 235,915 / 9,436 |
| CTO | Astra high | 4 | 445,262 | 257,087 / 7,876 |
| COO | Astra high | 3 | 299,005 | 182,619 / 7,247 |
| Developer-1 | Sol | 1 | 178,156 | 87,385 / 5,075 |
| Tester | Sol | 1 | 176,791 | 67,268 / 7,019 |
| Reviewer | Astra high | 1 | 164,333 | 139,811 / 2,504 |

Whole cycle: 1,948.3 s elapsed including shutdown; 1,945,359 worker ms; 1,159,571 input, 43,917 output and 9,610,592 cache reads. 386 steps and 368 tool events. By summed adapter intervals: shell 377.284 s (179), patch 236.153 s (15), read 35.441 s (130). Intervals can overlap and are not exclusive model or CPU time. Separately 99 member commands took 210,095 µs of server handling and produced 240,240 response bytes. `report` accounted for 143,327 bytes across 17 calls; this does not establish unnecessary reads. Repeated inline results: 16,488 of 32,092 bytes. The [next proposed comparison](../../../.noxlet/backlog/l10-operations.md#one-reversible-test--one-capacity-opinion-before-selection) would remove a redundant capacity consultation only when the earlier assessment remains applicable. Not adopted.

L10 used fewer launches than L06 but had different work and no revision correction; no causal savings claim. No independent wall clock at the product acceptance boundary. Billing, remaining quota and generalization to higher concurrency remain unknown. Controller stopped with nine completed tasks, two completed deliveries, zero workers and no remaining trial processes. Private state removed.
