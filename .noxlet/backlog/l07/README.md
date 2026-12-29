# L07 · Faster responses, failed acceptance · 2026-12-29

**CEO decision r2: do not adopt batching.** One wrong-target recommendation per arm failed the precommitted 8/8 gate. The paired arm used less response time in all four blocks. It did not establish reliable guidance or company-wide savings. No process, authority, product or release change.

## Trace and reproduction

Disposable trial checkout `2dfafa130aef46b0c770f2f2abe523530f32b4d2` including the L05/L06 trial baseline. One root t1/th1, one slot, OpenCode `niner/cx/gpt-6.3-astra#high` throughout. The Founder supplied the mission, team, isolated environment and limits. No operator relay, correction, extra approval or rescue observed. These were real Noxlet member launches on synthetic support tickets; the commands in answers were never executed.

CEO t1/1 consulted CPO x2, CTO x3 and COO x4. Before any response jobs, t1/2 recorded `r1` (2026-12-29 L07 pre-registration: matched CPO ticket triage), committing SHA-256 [plan](plan.md) `a41a710846569c04e16f8e40ef4c88486619b156b6eca1efd1f14b48cc37fe3a`, [common input](inputs.txt) `feaa1c314c1579f2…`, [tickets](tickets.txt) `394c75e202487d4c…`, [rubric](rubric.md) `a4e81ab6fed72f3b…`. The plan records the diagnosis from L01–06, competing explanations, thresholds and advice. Each `Operator triage` task body = inputs.txt + one LF + its ticket line(s), each LF-terminated. Keys `l07-q1` through `l07-q12` in receipt order. IDs inside tickets are fictional and independent of trial IDs.

Receipt order below, one generation per task. S = separate, P = paired. Every response includes the command target shown below; all commands begin with `noxlet`. V numbers identify rows in CTO t17. Time is summed worker ms from member `report`, not wall time. Tokens are input/output.

| Block | Job | Arm | Ticket → blind ID | ms | Tokens |
|---|---|---|---|---:|---:|
| 1 | t5 | S | FIR V10 | 5348 | 10069/85 |
| 1 | t6 | S | WAX V06 | 4174 | 10063/99 |
| 1 | t7 | P | FIR V01, WAX V03 | 5899 | 10117/158 |
| 2 | t8 | P | JET V02, IVY V07 | 5488 | 10112/141 |
| 2 | t9 | S | JET V09 | 4551 | 10056/92 |
| 2 | t10 | S | IVY V11 | 4574 | 10071/95 |
| 3 | t11 | P | OAK V12, RAY V13 | 5955 | 10123/156 |
| 3 | t12 | S | OAK V05 | 5660 | 10069/88 |
| 3 | t13 | S | RAY V08 | 4080 | 10069/77 |
| 4 | t14 | S | ELM V16 | 4245 | 10072/80 |
| 4 | t15 | S | SUN V15 | 4236 | 10062/79 |
| 4 | t16 | P | ELM V14, SUN V04 | 5746 | 10119/145 |

Two serial admission waves, t5–10 then t11–16. At midpoint t1/3: 12 launches including current, 18 unreserved, 309.189 s for 11 measured. Before scoring t1/4: 19 launches, 11 unreserved, 364.519 s for 18 measured. First-arm sequence S/P/P/S by assignment; report sorts by job, not start timestamp, so exact within-wave start order was not independently timed. Each body was checked against the frozen inputs. The CEO inspected results via `task show`; no response text was posted to the common discussion. Generic consultation and r1 were visible; sibling task answers were not supplied. All response jobs and scorer: `resumed=false`, one step, zero tools, no observed contamination. These are checks on exposure, not a security boundary or proof of independence.

## Independent check

CEO t1/4 split results in ascending job and line order, removed Markdown backticks only and used Python `random.Random(72926).shuffle` on the 16 lines, labeling them V01–V16 in shuffled order. CTO t17 received the rubric, reference, tickets and unlabeled-by-arm lines together, with instructions to score each independently and flag ambiguity. No condition key, trial job IDs, timing or grouping accompanied the lines. CTO knew the hypothesis and saw repeated codes and similar language; reported no inferred mapping. CEO verified the scored packet, then disclosed the mapping to COO t18 after t17 was final. No rescoring.

| Code | Both responses: read target and essential conclusion | S / P bits (S,E,A,U,I) |
|---|---|---|
| FIR | `task show t11`; t6 and t11 declared, not proof of exact reading | 11111 / 11111 |
| WAX | `thread show th8`; x7/m12 queued, no proof of permanent loss | 11111 / 11111 |
| JET | `task show t14`; d6 resolved, t9 parent, no success guarantee; **both critical** | 11011 / 11011 |
| IVY | `report --json`; 5,400 known, one of three runs unmeasured | 11111 / 11111 |
| OAK | `wait m21`; m25 linked, no resubmission | 11111 / 11111 |
| RAY | `task show t19`; sole failed blocker, effects unknown | 11111 / 11111 |
| ELM | `status --verbose`; three queued, neither x4 membership nor dispatch order known | 11111 / 11111 |
| SUN | `decision show d4`; pending for t16 despite r8 | 11111 / 11111 |

Locked scores: 39/40 each, 7/8 accepted each. V09 said “Run noxlet task show t14 to check the original assignment, its status and recorded result.” V02 said “noxlet task show t14 to inspect the original assignment’s status and result.” Both acknowledged t9 but sent the returning operator to the child rather than `noxlet task show t9`. This meets CPO's wrong-target objection. No observed loss of data or unauthorized action. “Original assignment” may itself invite competing interpretations; the reference did not explain parent traversal. The rubric was fixed before measurement. CTO accepted V11's awkward “only 2 measured input tokens” in light of its subtotal and missing-run explanation. One scorer and one shared failure cannot establish quality equivalence or causality.

## Accounting and assessment

| Scope | Launches | Worker ms | Input | Output | Cache reads / writes |
|---|---:|---:|---:|---:|---:|
| S responses | 8 | 36,868 | 80,531 | 695 | 0 / 0 |
| P responses | 4 | 23,088 | 40,471 | 600 | 0 / 0 |
| CEO design, dispatch, inspection and routing t1/1–5 | 5 | 337,875 | 202,390 | 7,868 | 2,434,990 / 0 |
| Shared advice x2–4 | 3 | 23,556 | 27,554 | 561 | 0 / 0 |
| Mixed scoring t17 | 1 | 12,972 | 12,123 | 480 | 0 / 0 |
| COO audit t18 | 1 | 39,083 | 26,929 | 920 | 90,690 / 0 |
| Known subtotal | 22 | 473,442 | 389,998 | 11,124 | 2,525,680 / 0 |

- Per arm: one rejected ticket charged in full, zero failed launches, retries, corrections, operator interventions or arm-only coordination. No work discarded. S/P block totals in ms: 9522/5899, 9125/5488, 9740/5955, 8481/5746. Same acceptance denominators within each block (2,1,2,2). P won 4/4. Primary: 36.868/7 = 5.267 vs 23.088/7 = 3.298 s per accepted answer; (36.868 − 23.088)/36.868 = **37.38%**. The 13.780 s difference includes rejected work; it does not price repairing it.
- COO t18 independently confirmed the arithmetic and recommended rejection. Sensitivity only: allocate full mixed dispatch/design generations t1/2–4 and scoring equally, (119.828 + 25.408 + 30.882 + 12.972)/2 = 94.545 s each. Then 131.413/7 vs 117.633/7 = 18.773 vs 16.805 s, **10.49%** lower. This is a conservative proxy, not a measured recurring workflow. Do not double-count it. Overall shared overhead already 413.486 s versus 59.956 s response work. CEO activity alone dominated; adding a CEO round trip for every pair would undermine the rationale.
- Member report at t1/6: 23/30 acknowledged incl five CEO resumptions, seven unreserved. 22 measured, 70 tool calls; final synthesis still running, its time and tokens unknown. All 14 children and three consultations done. No whole-cycle wall or billing estimate. Another full comparison cannot fit the remaining launch allowance.

## Proposed procedure only

For a future authorized replication, let the product owner triage within existing grants. Use separate work for urgency, ambiguous ownership, shared dependencies, different audiences or actions that change state. Compare only two already-ready, unrelated read-only tickets with the same audience and evidence needs. Give each a stable code, exact snapshot, common reference and one independent answer line. Never wait to fill a batch. Keep prior answers out of context, counterbalance, independently check each ID, command and limit against a frozen key before use. Reject the affected guidance on a wrong target; track correction and review cost. Stop grouping on leakage, any critical error or failed cost gate. Reserve CEO escalation for conflicting mandates, not routine routing. This pilot does not authorize applying the procedure.

**Next proposed owner: CPO, pending fresh authorization.** First isolate target selection, not batching. Eight new matched single-ticket scenarios, alternating parent and child requests with distinct IDs and explicit intent, compare unchanged brief vs one extra check: “Identify whose outcome is requested, then match the read command to that ID.” Counterbalance order, no prior answers. Allow 16 response launches plus independent blind CTO scoring, COO audit and coordination within a newly approved envelope (proposed one slot, 30 launches, 3300 s, protect six launches/600 s for checks and closure). Require fewer wrong targets, 8/8 first-pass candidate, no critical errors or assistance, and no increase in total time per accepted answer including coordination and rework. A clean baseline weakens the diagnosis; persistent errors argue against the check. Reconsider batching only after trustworthy targeting and a fresh cost comparison. The strongest case for immediate use—equal observed scores and four time wins—loses to the same unresolved user error and uncertain recurring overhead.
