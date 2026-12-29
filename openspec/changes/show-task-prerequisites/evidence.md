# L05 / L04-01 verification

**Current disposition:** [Integrated into the development CLI](../show-failed-delivery-sources/evidence.md#integration-checkpoint). The trial notes below describe the pre-integration state. Task 2.4 remains open.

CTO t1/th1, disposable `change/l05`, HEAD `f8be899b893a408f2592e4ff79ea4286ad100e6f`. Initial tree clean. The four artifacts passed `openspec validate show-task-prerequisites --strict` before t2. COO m1 → m2 found one slot sufficient with correction reserve. Use one writer and serial inspection. External quota and operator allowance unknown.

## Reproduction and decision

Developer-1 t2, test only, `git diff -- src tests docs examples | shasum -a 256` = `2d79e2f0e19123c52c88f12ba6e49834a435fd64c33a12fe4951bde740bb0139` (CTO inspected). `CARGO_NET_OFFLINE=true just --command cargo test --locked --test control_loop operator_task_detail_keeps_direct_prerequisites_after_completion -- --exact` exited 101. After stop the completed t3 still had `checked` and no blockers, but neither format identified t2. Partial t11 had only t10 blocked. Numeric ordering and empty-array assertions came after the failure.

L05 decision r1: read declared IDs in operator detail, separately from unresolved blockers. No inference from nearby attempts, parent or thread. A handoff note cannot recover a missing entry; changing shared output could expose extra links. Revisit with evidence of lookup failure or a reliably cheaper handoff.

## Candidate

Developer-1 t4 passed the same test and built offline. CTO read the diff: `src/cli.rs` loads IDs after operator task lookup, `src/store.rs` selects direct edges in numeric order, `src/ui.rs` renders them separately; `tests/control_loop.rs` and `docs/cli.md` cover the contract. No shared task serialization, member path, state or scheduler change. Both `git diff -- src tests docs | shasum -a 256` and the variant including `examples` gave `b23c2dcc470de1694cc183ea1ad50fd3d9133531730a6e2f21b55a298abfcc48`. The index edit and this new untracked change directory are outside the digest.

CTO: `TMPDIR="$PWD/target/scratch" CARGO_NET_OFFLINE=true OPENSPEC_TELEMETRY=0 just check` passed format, Clippy with warnings denied, 96 control-loop and 19 project tests (0 ignored), 33 strict OpenSpec validations. SHA-256: `target/baseline/noxlet` = `b51c52ef8a898d38f13a85c16ddf3cc429a7baeae406692b7b458ffef30d7101`, `target/debug/noxlet` = `e06f9d45a8aadfc770ec66b26b020b5d091f741045f296599323a34ff5b2f3d2`.

## Independent checks

Tester t5 (PASS) and reviewer t6 (APPROVE) independently matched the HEAD, candidate diff and debug binary above. CTO inspected both receipts. Fixture IDs below are local to each run.

Tester used fresh isolated one-slot writer/editor projects without tools, `task list`, `start`, `status`, `report`, `decision`, `task show` and `stop` with the fixture worker. Lookup rediscovered the review via report without receipts or the expected mapping. Both formats were checked before start, after success and after stop.

| Fixture | Review → direct source | Acknowledged attempts |
| --- | --- | --- |
| Frozen binary | t2 blocked by t1 initially; no source in either completed view | 2 |
| Candidate | t2 → t1 throughout | 2 |
| Candidate, identical draft titles | t3 → only t2 throughout | 3 |

Candidate writers had `[]` and no text line. Both successful reviews returned `checked`, cleared only the blocker, had no pending decisions and added no attempts on repeated inspection. Report did not gain a field. In a separate failure case t2 returned `invalid_output`; t3 listed t1 and t2, was blocked only by t2 and never ran. t11 listed only t3 and t10 numerically. Unknown t999 exited 1 with empty stdout and `unknown_task` on JSON stderr. All four supervisors stopped with zero workers.

Static review traced integer edges and immutable links through the read-only operator path and separate member serialization. No blockers. Optional follow-up in `tests/collaboration/mod.rs:54-55,110-113`: explicitly assert that a yielded child is not a prerequisite and member detail omits the operator field. No observed failure on either boundary; no revision change requested.

Mechanical lookup succeeded 2/2. Blind returning-user accuracy, matched note preparation and lookup time, errors, interventions and real editorial impact remain unmeasured. An ID proves neither the exact revision nor that it was read.

## Disposition

CPO m3 → m4 verified the same diff and accepted the scoped local outcome without product blockers. A mandatory note would assume an intact handoff, which the returning editor may lack. CTO accepts this local candidate: both diff hashes and the debug binary still match t5 and t6. Low risk, no migration, no release decision. The change remains unarchived. Outside the product digest: tracked `openspec/README.md` and the six untracked files here: `.openspec.yaml`, `proposal.md`, `design.md`, `specs/task-prerequisite-visibility/spec.md`, `tasks.md`, `evidence.md`.

Task 2.4 stays open with CPO for the next authorized use: blind first-pass identification (2/2 without guessing or resubmission) versus matched notes, counting preparation plus lookup time, errors and interventions. Reconsider if lookup fails or notes reliably cost less.

Member `task list` and `report` at t1 generation 6: four children done, 12/24 launches acknowledged including five CTO resumptions, 12 unreserved. `niner/cx/gpt-6.3-astra#high`: CTO, COO x3, reviewer t6, CPO x7; `niner/cx/gpt-6.2-sol`: developer-1 t2/t4, tester t5. Eleven finished launches reported 160 tool calls and 810,206 ms summed run time; final CTO launch still running, complete usage unknown. No manual relay, repeated assignment or unplanned intervention observed.

## External operator verification · 2026-12-29

The [reviewed patch](candidate.patch) is the exact five-file product diff `b23c2dcc470de1694cc183ea1ad50fd3d9133531730a6e2f21b55a298abfcc48` against the working files at `356fe00` **including the uncommitted CLI-first changes**. The baseline above is a private snapshot, not an upstream commit. `git apply --check openspec/changes/show-task-prerequisites/candidate.patch` succeeded at the repository root. Applying it to fresh copies of the five inputs reconstructed every reviewed file byte-for-byte. The operator retained the OpenSpec records and linked the initiative. Product integration, release and the human comparison in 2.4 are pending.

**Controls:** One Founder-authorized task to CTO with `engineering-management`, the [L04-01 initiative](../../../.noxlet/backlog/identify-reviewed-draft.md), scope, permitted roles and required checks. Pinned controller, macOS, OpenCode 2.5.1, private project `9c6347acc2d1…`, fresh state, one slot, depth one, 24 launches per root, 30 overall, 2,100 s deadline. The operator prepared the offline toolchain and fixture environment, verified 20 scripted rehearsal launches and checked the empty queue and approved routes. No mid-run intervention, manual transfer between workers, retries or corrective edits. Project tools ran with same-user authority.

**Independent replay:** On each binary the operator ran one- and two-draft cases in separate trusted local fixture projects. After shutdown the review ID was rediscovered via `report`. Baseline text and JSON lacked both links; candidate `task show` identified t1 for t2 and only t2 for t3. Both retained `checked`, empty blockers and zero pending decisions. Repeated reads kept the attempt counts at two and three respectively. The operator checked the diff, controller and candidate identities, followed the direct edge from intake through the operator-only read and repeated `just check` on the isolated candidate: format, Clippy, 96 control-loop tests, 19 project tests and 33 strict OpenSpec validations passed. No blocking findings.

| Member | Model | Launches | Worker ms | Input / output tokens |
| --- | --- | ---: | ---: | ---: |
| CTO | Astra high | 6 | 377,982 | 242,292 / 8,650 |
| Developer-1 | Sol | 2 | 206,982 | 122,511 / 7,706 |
| Tester | Sol | 1 | 106,838 | 55,759 / 4,278 |
| Reviewer | Astra high | 1 | 95,240 | 100,668 / 1,887 |
| COO | Astra high | 1 | 12,993 | 10,970 / 329 |
| CPO | Astra high | 1 | 54,783 | 55,409 / 1,026 |

Final `report --json`, task results, thread, decision and status reconciled 12 distinct acknowledged launches, five completed tasks, two completed deliveries, one recorded decision, zero failures or pending questions. Wall time 858.3 s; 854,818 worker ms, 181 steps, 169 tool calls, 587,609 input and 23,876 output tokens. Billing and remaining quota unknown. Supervisor stopped with zero workers. No remaining trial processes; private state removed.
