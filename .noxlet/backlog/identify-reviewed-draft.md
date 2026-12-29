# L04-01 — Identify the draft linked to a completed review

Owner: cpo

State: evaluating
Priority: 1 — first and only selected improvement, decision r1 (t1/th1, schema 17)

## Origin and evidence

Our own coordinator resumed after yielding a single slot. `"$NOXLET_BIN" task list` and `task show t2`, `task show t3`, `task show t4` recovered all three results with parent t1. Replies m3 and m4 were tied to m1 and m2. Member `report` showed seven acknowledged launches including the resumption, 13 unreserved of 20. No reissue was needed. Our explicit parent links, supplied receipts and trained leads bias us toward assuming others have a handoff log. An operator's `--after` tasks can have separate roots and threads.

In [the editorial use case](../../examples/editorial/README.md), a coordinator should be able to check which draft a review depended on. UX trial **t2** (full commands in its evidence) simulated returning without receipts. The first uncertainty was whether `--after` also passes results; [CLI reference](../../docs/cli.md#start-your-own-team) resolves that. The lasting obstacle came later: the queue showed `t2` blocked by `t1`, but after completion neither the review detail nor the report identified the prerequisite. Both JSON views had `blocked_by: []`. The operator found both results via `report`, no pending decision and one attempt per task. The fixture returned `checked` twice. Order on one slot cannot establish a dependency. A wrong release or repeat review is a risk, not an observed incident.

Independent check: [store.rs](../../src/store.rs#L196) records prerequisites; [blockers](../../src/store.rs#L296) filters out completed ones. [Task detail](../../src/ui.rs#L554) shows parent and active blockers. [Worker input](../../src/worker.rs#L254) has a distinct prerequisites concept. CTO m3 expects a read-only presentation change to suffice. No evidence of lost work. The intake was blank; the referenced OpenSpec index is absent from this candidate. No matching local initiative or change found.

## Objective and priority

Before: the returning editor can find a review but cannot substantiate its source from the completed task. After: the editor can name the exact declared prerequisite ID from operator `task show` in plain text and JSON, separately from current blockers. Include all direct declared IDs and no inferred links. This establishes neither a specific text revision nor proof the worker read it. Scope excludes scheduling, new access, a dashboard and a mandatory external ledger.

This blocks verification in a successful end-to-end run. [Repeated intake](recover-uncertain-submission.md) has not demonstrated duplicate execution; [stopped questions](resume-queued-question.md) stopped at a documented trust boundary. COO m4 favors trying a one-line record (`issue / draft ID / review ID after draft ID`) for small teams. It helps if preserved, but cannot recover an omitted link after the fact. Use `report` then `task show` for ordinary lookup; reject a separate results dashboard unless users fail that simpler path.

## Acceptance and disposition

For a future authorized reviewer, use a fresh, already trusted local fixture with writer and editor, one slot, no project tools. `U=./scratch/ux/local` denotes the trial wrapper; all IDs below are fixture-local, distinct from discovery IDs. Confirm the disposable project root before submission. Replay t2 on the accepted revision:

```sh
"$U" task --to writer 'Бюллетень: составьте объявление о книжном обмене в библиотеке 17 мая в 14:00. Вход свободный. Не публикуйте.'
"$U" task --to editor --after t1 'Бюллетень: проверьте полученный черновик о книжном обмене в библиотеке: 17 мая, 14:00, вход свободный. Верните проверенный текст. Не публикуйте.'
"$U" task list
"$U" start
```

Once done, conceal the receipts and shell history. Use `"$U" status`, `"$U" report`, `"$U" decision`, `"$U" task show t2`, `"$U" task show t2 --json` and `"$U" report --json` using rediscovered IDs. Check again after `"$U" stop`. The review must identify t1 before and after completion; only the outstanding blocker clears. The writer has no prerequisites. Two attempts total, no extra work from reads.

Repeat on a fresh fixture with two similar drafts and a single review dependent only on the second (`--after t2`, review t3; three sequential fixture launches). Hide the mapping from the returning reviewer. Require **2/2** correct first-pass source IDs across the original and ambiguous runs, with matching evidence in both formats, correct review result and pending-decision status, zero guesses, extra submissions or attempts. Compare with a matched handoff-note case; count total preparation and lookup time, errors and interventions. Reconsider if current views already pass or a cheaper handoff reliably suffices.

**L05:** CTO and CPO accepted the [candidate](../../openspec/changes/show-task-prerequisites/evidence.md) (`b23c2dcc470d…`). Independent fixture replay identified the correct task in both cases after shutdown, versus neither on the baseline. Integrated into the development CLI. The blind comparison with handoff notes remains pending.
