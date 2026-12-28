# Assignments 4 and 5: editorial work · 2026-12-28

**Both accepted without unplanned intervention.** The [overnight trial](../resume-work-next-day/evidence.md) has its own state and schedule. These trials did not start or modify that project.

## Setup

macOS, base `07d1a5f`, pinned controller, OpenCode 2.5.1, authorized `niner/cx/gpt-6.2-sol` without an explicit variant. Each path used a new disposable project, database and worker home. The editorial projects contained a team definition, no Git checkout, no product source or OpenSpec files and no engineering instructions in the assignments. One slot, fresh sessions and no project tools. Each operator supplied one unaddressed thread post and queued the task or tasks before starting. The [criteria and answer key](design.md#acceptance-key-fixed-before-execution) were fixed before execution and the key was not sent to workers.

Local executable rehearsals checked that the editor received the writer's draft as a prerequisite, the coordinator received the correct child result, the shared source reached each member and no native session was passed. The live paths ran sequentially in separate projects. Each launch had one step and zero tool events. All supervisors stopped with no active workers, no outstanding questions and no retries. No human relayed or edited a result. Times include start through stop, excluding setup and scoring. Cache writes and reported costs were zero; billing is unknown.

| Path | Operator task submissions | Launches | Wall seconds | Prompt bytes | Input | Output | Cache reads |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Writer → editor | 2 | 2 | 11.76 | 2,529 | 24,736 | 349 | 0 |
| Checker alone | 1 | 1 | 5.62 | 1,602 | 2,726 | 142 | 9,728 |
| Coordinator → checker → coordinator | 1 | 3 | 13.54 | 5,772 | 37,578 | 333 | 0 |

## Assignment 4 — a public notice

The [reusable example](../../../examples/editorial/README.md) contains the actual brief, prompts, team and final notice. The writer used 6,253 ms and the editor 4,998 ms. The writer invented “Join Our Book Swap”; the editor received the draft through `--after` and kept the exact four-word heading. The body changed from “Come to Willow Library…” to “Visit Willow Library…”. The final two-line notice had a 40-word body. Independent inspection confirmed the event, date, time range, library, room, free entry, no registration, three-book limit per visitor and return of unswapped books. Neither parking nor refreshments were promised. No obstacle required intervention.

## Assignment 5 — paired review

The direct checker and the coordinated checker used identical member instructions and the same 1,602-byte prompt size. Both projects received the source facts and the twelve numbered claims in the thread. Each root received the same instruction: “Check each numbered claim against the source. List only incorrect or unsupported claims, in ascending order, one line per issue in the format NN: correction. Give exact corrected facts. For unsupported claims say unsupported and remove them. Do not add a heading, summary or any other text.” The coordinator was separately instructed to delegate once to the checker, then verify the answer against the source.

| Claim | Direct correction | Coordinated correction |
| --- | --- | --- |
| 02 | Work starts at 10:00. | Work starts at 10:00. |
| 05 | Capacity is 18 places. | There are 18 places. |
| 06 | Register by 5 June. | Register by 5 June. |
| 07 | One small electrical item per booking. | One small electrical item per booking. |
| 09 | Spare parts are charged separately. | Spare parts are charged separately. |
| 11 | unsupported; remove. | Unsupported; remove the free parking claim. |

Both final reviews identified all six discrepancies, with zero omissions, false positives or invented facts. The coordinator delegated, yielded the slot and returned the child answer verbatim on generation 2. The direct checker took 5,209 ms. The coordinated worker times were 3,785 ms, 4,752 ms and 4,419 ms. Both paths took one task submission plus the same source setup. Coordination also needed a second member definition and delegation permission. It added two launches and 7.92 seconds without improving this score.

For a short review with a fixed source and rubric, start with a single specialist. Do not generalize this one pair to ambiguous work or monetary savings: cache hits differed, the same model played both roles, and the answer key had a ceiling of six findings. The only friction here was the extra coordination overhead. No new runtime behavior is needed.

## Verification

Executed the example shell block verbatim in a new directory. The thread post created no deliveries and `t2` was blocked by `t1`. The fixture then verified the draft passed through to the editor. `just check` passed formatting, Clippy, 82 control-loop tests, 11 project tests and 21 strict OpenSpec validations. All 56 local documentation links checked resolved. Temporary trial state was removed.
