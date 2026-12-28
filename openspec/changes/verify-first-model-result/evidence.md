# Assignment 2: from the offline queue to a first result · 2026-12-28

## Baseline

macOS, base `dfd10d6`, pinned controller outside the candidate. A single queued starter task with the slow executable reproduced the original `start`, `status`, `decision`, `stop` sequence: readiness was true, one task was running, no questions were pending, and stopping interrupted generation 1 with `stopped` and no result. The same sequence with a three-second local fixture returned `37` when the operator inspected `task show t1` until `done` before stopping. The failure is an ordering problem in the walkthrough, not a supervisor defect.

Missing trust returned `untrusted_project`; setting trust without a model returned `missing_model`. Neither consumed an attempt. Repeating `init --json` returned the same project ID and preserved `t1`. The derived `worker-home` directory was alongside the actual database. OpenCode standalone `auth list` in an empty isolated home succeeded. A separate local fixture confirmed a waiting question survives shutdown, accepts an offline answer and resumes to completion after restart. This short check is not the next-day roadmap assignment.

A failed local worker returned `worker_exit`. Stopping and restarting the supervisor did not create a second attempt. This distinguishes a startup refusal from an executed failure.

## Team assignment

The external operator pinned the controller and gave `developer` a disposable candidate, the original documentation and three local probes. `tester` had a separate assignment with `--after t1` and read-only instructions. Both used OpenCode with `niner/cx/gpt-6.2-sol`, one slot, one allowed launch per task and isolated worker state. The nested probes used their own clean environments and fixture executable. No real provider credentials were needed by the probes. The controller stopped after 148.4 seconds with both tasks done, no operator answers, retries or manual handoffs.

| Member | Worker ms | Steps | Tool events | Prompt bytes | Input / output | Cache read / write |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| developer | 96,925 | 13 | 12 | 2,499 | 48,150 / 3,508 | 211,494 / 0 |
| tester | 50,822 | 15 | 14 | 2,213 | 58,953 / 909 | 305,266 / 0 |

The developer reproduced the interruption, moved supervision before optional group work, substituted an independently checkable sum and documented worker setup. The tester compared both guides and ran all three probes, confirming the failure and corrected ordering. The tester identified missing advice for waiting and incorrect answers. Both missed a field-name error: `task show --json` uses `evidence`; the report uses `result`. During independent acceptance the operator corrected that field, covered waiting and wrong answers, retained monitoring guidance and clarified custom-provider setup. **Accepted after one manual documentation correction**, not counted as intervention-free. The probes' summary used the label “result”; checking the exact public response was essential.

## Independent first result

In a new starter project with spaces in its path, queued the exact README title for `author` before configuring a route. After both expected startup refusals, verified no attempts, the original task ID and unchanged project identity. Checked `team show author`, one queued task and zero queued deliveries. Ran the slow fixture first, then a separate authorized live starter with a fresh home. Both went from `running` to `done`, with `task show t1 --json` reporting `evidence: "37"` and `report --json` reporting `result: "37"`. After `stop`, the answer persisted, the worker list was empty and exactly one generation had run. No other starter work was submitted.

Live `author`: OpenCode, `niner/cx/gpt-6.2-sol`, no tools, one launch and one step, 3.85 seconds from startup through inspection (3,697 ms worker time), 1,056 prompt bytes, 12,305 input and 35 output tokens, no cache reads or writes. All three live launches reported zero cost, not independently verified billing. Temporary projects and worker homes were removed.

Also exercised the README and CLI setup blocks together with a local fixture, a temporary demo path and isolated `auth list` in place of interactive login. The live trial provisioned only the already authorized provider through a private import, not an interactive login. Verified `auth login --help` syntax; first-time interactive authentication, other providers and Linux remain unverified.

`just check` passed formatting, Clippy, 82 control-loop tests, 11 project tests and 19 strict OpenSpec validations. `git diff --check` passed and 48 local links resolved.
