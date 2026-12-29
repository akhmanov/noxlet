# Find the assignment to check from a recorded choice

Owner: cpo · State: accepted locally · L11 cycle 2 · Discovery: t11 · CEO selection: r2 · Product receipt: t19

## Product acceptance — [show-decision-task-source](../../openspec/changes/show-decision-task-source/)

**Accept the one-read lookup on the cumulative candidate.** In three fresh stopped projects I shuffled the cases and hid setup receipts. Starting from the remembered SMS limit, I excluded the replaced row and rows without a task. One unfiltered `decision list --verbose` per project gave three correct first inspections: A r2 → t1 North, C r3 → t2 South, B r2 → t2 South. I opened each selected task before auditing the records. The plain lists still matched across cases. Previously neither human list distinguished the three cases; proving uniqueness took four reads with individual details.

- All three tasks showed the selected record, waiting with zero attempts. After separately rejecting each selected assignment in its fixture, `task show` showed rejected with zero attempts. The verbose and JSON lists were unchanged across rejection. **Use the link to choose what to inspect; check the task for state.**
- All 9 task links matched individual details, including the replaced SMS and replacement email rows. All 6 discussion/project rows lacked a task. A separate discussion choice with task-like text in both title and reason still had a dash in the Task column. Filtered lists and embedded decisions showed only their own records without the extra column. Ordinary and verbose list JSON matched.
- [Cycle 1](identify-task-notes.md): both reversed correction pairs matched the message log (4/4); neither venue post nor a discussion-only time correction gained a task. Plain and JSON discussions matched across swaps. Status, report and log JSON stayed stable around reads throughout. No supervisor was started.

Revision (SHA-256): `git diff -- src tests docs` `6c0845f28c5f3789aaacfb6d12d52d6dee83797325dbb9d673f014fe7e279714`; `target/debug/noxlet` `e0b682418fdfd47b48ab8b470033983d1e7662a95351fd2dd7d4a7efa5510037`.

This is local product acceptance under r2. The stopped operator probes cannot originate delivery-only choices or member replacements with different sources. Member visibility, those cases and full compatibility remain engineering checks. The before comparison uses t11, not a replay of the preserved binary. No external editor or completed rewrite was observed. Defer more work until the unaided return comparison below; reopen on a wrong first inspection or false attribution.

## Origin and impact

After our restart the team had a named allocation record and a preserved candidate. Those handoffs and our use of JSON make lookup unusually easy. The [first cycle](identify-task-notes.md) deferred the reverse lookup because structured output worked. This is about starting with a remembered constraint, not a [question just answered](find-result-after-decision.md) or a known [review's prerequisite](identify-reviewed-draft.md).

A returning editor wants to check the notice with a still-unreplaced, task-specific SMS limit before asking for a rewrite. Which `task show` should they open? In three stopped simulations the **same human list required different next commands**. Even the record to follow changed. Guessing by first matching title could send the editor to the email assignment or a general policy. No actual wrong rewrite, completed result or external demand was observed.

## Reproduce on the accepted first candidate

Use three fresh isolated starter projects, supervisor stopped throughout. Fixture IDs below are local. In each, `init`, `thread Notices`, then `task --to author --thread th1 --require-approval "Draft North notice"`; repeat for South and West in order. For r1 through r4 run `decision add "Keep under 160 characters" --reason "SMS limit"` with the following source arguments. Add `decision add "Use full copy" --reason "Email only" --supersedes r1`, then `decision answer d3 reject` for unrelated West.

| Case | r1 | r2 | r3 | r4 | SMS record → inspect | Email replacement r5 |
| --- | --- | --- | --- | --- | --- | --- |
| A | `--task t2` | `--task t1` | `--thread th1` | none | r2 → t1 North | t2 |
| B | `--task t1` | `--task t2` | `--thread th1` | none | r2 → t2 South | t1 |
| C | `--task t1` | `--thread th1` | `--task t2` | none | r3 → t2 South | t1 |

Hide receipts. Count reads to select the record and task, excluding setup, subsequent result inspection and audit. A/B swap tasks only; B/C swap task and discussion sources only. Plain and verbose `decision list` each matched across all cases, with r1 visibly superseded but **0/3 uniquely supported selections**. Verbose task list, report and discussion were also invariant. Pending approvals identified the two waiting assignments, not their choices.

- **Unknown IDs:** list then `decision show` on the three unreplaced SMS candidates proves the unique match in four human reads per case. Stopping at the first positive takes two in A/B and three in C but does not rule out another match. List plus `log` takes two reads and a manual record-ID join. `decision list --json` already solves all three in one read: match title, null `superseded_by` and non-null `task`. No improvement claimed for scripts.
- **Known task:** `decision list --task ID --verbose` or human `task show ID --verbose` already distinguishes SMS from superseded SMS plus email in one read. West has no records. With a known record, `decision show ID` already identifies its source. Keep these paths. A handoff naming IDs helps future returns but cannot disambiguate these existing titles.
- **Limits:** Both candidate tasks were waiting, zero attempts. Separately reject the selected SMS task via its approval question. The record list still matches; `task show` now says rejected. Status, report and log JSON were stable around reads in both phases. A recorded association cannot establish execution, applicable revision, acceptance or authority.

## Objective and acceptance

Prioritize one verbose human operator `decision list` read over a new search or results view. Show each row's own existing `task` when present, distinct from authored text. No inference from topic, order, thread, supersession or delivery. Preserve author, reasons, order and replacement history. No stronger missing link demonstrated: known-task inspection already exposes choices and prerequisites; completed-result quality was outside these stopped probes.

1. Select the correct SMS record and `task show` command **3/3 in one human read each**, no event join. Check all nine task links including old r1 and new r5 against individual details; zero labels on the six discussion/project rows. Check a delivery-only record is never a task where coverage permits. Do not assume every successor shares its predecessor's source.
2. Independently open the selected task and distinguish waiting from rejected after the separate rejection. Preserve the historical association both times. Keep default text, known-task views, record detail, JSON including verbose JSON, member visibility and execution stable. Repeat stopped-state checks and [cycle 1](identify-task-notes.md) on the same frozen cumulative revision.
3. Selection depends on CEO allocation, CTO feasibility (m5), COO reserve (m6), a separate linked OpenSpec change and independent verification. Decline if sources are ambiguous, checks cannot fit, any false link appears or scope must expand. Fall back to the JSON predicate or list/detail checklist. Reassess after an unaided return with unfamiliar choices: compare correct first inspections, assistance, time and repeat requests. Defer further investment if guidance performs equally well. Frequency and time saved remain unknown.
