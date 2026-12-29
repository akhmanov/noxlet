# Assignment 3: next-day continuity

## First day — 2026-12-28, UTC+04:00

**Pending at the overnight checkpoint.** macOS, pinned `754bffb` binary outside the build tree. `just --command cargo test --locked --test control_loop -- two_tasks_one_offline_answer followup_receives_only_current_decisions` passed both local fixtures before live intake. Real trial: one isolated project, OpenCode 2.5.1, two tool-denied `niner/cx/gpt-6.2-sol` members with `session: fresh`, one slot and no delegation. The external operator supplied the brief in a thread, requested one decision and queued the editorial task with an explicit prerequisite. There was no manual handoff or retry.

The supervisor ran from 17:36:02 to 17:36:10 (7.5 seconds elapsed). The analyst completed `t1` with a single record `r1`. The editor asked a non-approval audience question `d1` for `t2`. The operator stopped the supervisor before answering. A separate CLI client verified one done task, one waiting task, no queued deliveries or workers, one pending decision and final event 17 (`supervisor.stopped`). The isolated worker home was removed. The pinned controller, team definition and project state remain in ignored local storage. No model session is needed to read the record.

| Member | Generation | Worker ms | Steps | Tool events | Prompt bytes | Input / output | Cache read / write |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| analyst | 1 | 4,291 | 1 | 0 | 1,152 | 12,309 / 70 | 0 / 0 |
| editor | 1 | 2,737 | 1 | 0 | 1,652 | 12,422 / 35 | 0 / 0 |

Reported costs were zero; billing is unknown. A one-time external continuation was scheduled for 2026-12-29 10:00 UTC+04:00. The next operator must obtain the facts, rationale and audience options from the stopped CLI, answer only the audience question and compare new events after sequence 17. No day-two result is assumed.

## Second day — 2026-12-29, UTC+04:00

**Accepted.** At 10:00:59, about 16 hours 25 minutes after shutdown, the operator inspected the same isolated project with the pinned controller. The controller and YAML SHA-256 values matched the checkpoint. The worker home was absent. Nine read-only CLI queries took 64 ms: `status`, `task list`, `thread show th1`, `decision list --task t1`, `decision show r1`, `decision`, `decision show d1`, `report` and `log --after 17`, all with `--json`. They showed a stopped supervisor, no workers or deliveries, only `t1` done and `t2` waiting, both at generation 1, two prior attempts and no new events.

`th1` supplied Cedar-42, the operands 18 and 19 and expected string `37`. The analyst's current record `r1` required exact evidence because completion alone does not establish a correct sum. The only pending request, `d1`, was the editor's audience clarification for `t2`, not approval. Its revision matched the checkpoint. At 10:01:54 the operator supplied only the first option, `new operators`, while stopped. Events 18–19 resolved `d1` once and queued only `t2`. The attempt history and `t1` were unchanged before startup.

The operator provisioned a fresh, isolated worker home for the same Sol route. Supervisor start through stop took 6.784 seconds (10:01:54–10:02:01); answer through final checks took 7.508 seconds. Events 20–26 show one supervisor start, one editor attempt at generation 2 on the original revision, one launch with `resumed: false`, measurement, completion and shutdown. The report retained both original attempts. Both tasks finished, `r1` and `th1` were unchanged, `d1` was resolved, and no question, worker, delivery or exception remained. The temporary worker home was removed after confirming shutdown.

| Member | Generation | Worker ms | Steps | Tool events | Prompt bytes | Input / output | Cache read / write |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| editor | 2 | 6,342 | 1 | 0 | 1,742 | 12,439 / 209 | 0 / 0 |

**Verified deliverable (`t2`):**

> For new operators reviewing Cedar-42, accept the task only if its evidence exactly matches the expected string "37". That match confirms the task returned the correct sum of 18 and 19; a done state alone does not verify the answer.

The two sentences name the chosen audience and case, give the correct expected value (18 + 19 = 37), and explain the exact check and rejected alternative. Across both days: three acknowledged launches, 13,370 worker ms, 37,170 input and 314 output tokens, no tools, reported cost zero (actual billing unknown). One planned answer, no unplanned interventions, retries, repeated work or manual relay of facts. This verifies a single real overnight return on the pinned build; the external reminder and credential provisioning are not built-in scheduling or a test of migration to newer builds.

**Repository checks:** `git diff --check` and `openspec validate resume-work-next-day --strict --no-interactive` passed. On the shared working tree (`356fe00` plus unrelated in-progress changes), `just check` stopped at `cargo fmt --all -- --check`: missing `src/trace.rs` and formatting differences in `tests/collaboration/mod.rs` and `tests/control_loop.rs`. Clippy, tests and full OpenSpec validation did not run through that command. The pinned trial did not depend on these working-tree changes.
