# Local autonomy MVP · 2026-12-27

Candidate: working diff on `change/complete-bounded-autonomy` against `2430214`, including the three earlier uncommitted changes. macOS arm64. Verified the CLI help for `goals add`, `missions add` and `decisions`. Schema 5 is installed transactionally through `init`.

Final `just check`: rustfmt, Clippy with warnings denied, all 61 integration tests (52 control-loop and nine project), and strict OpenSpec validation of all four changes passed.

## Walkthrough and review

- `mission_choice_review_rework_and_idle` runs the compiled CLI against a temporary project and a deterministic OpenCode-compatible executable. FIFO did not discover work. The opt-in lead proposed a task with a product question. While stopped, a comment left the task waiting; the operator's explicit answer reached the worker. The reviewer requested correction, then approved the replacement. The next discovery returned idle with one search still available. Restart did not spend that budget.
- Traced operator input through the selected goal, pinned workflow, shared claim and terminal transaction. A concurrent manual addition won against a normalized duplicate. Disabling an in-flight search discarded its result. A rejected question insert rolled back the entire candidate; recovery held the lost round. Empty results require explicit wake, and budget exhaustion is durable.
- Profile tests exercised startup denial, forbidden tool output from a hanging process and no-tools persistence across restart. A local Git fixture with uncommitted edits ran in a detached worktree at the committed HEAD. An edit in a retained worktree blocked reuse after restart. Neither checkout was reset. A numeric retry delay survived stop, restart and early resume. Tests advanced the persisted deadline, verified dispatch of the next task and bounded rediscovery by remaining attempts.
- Initial full parallel run reported four adapter probe failures. Those four passed in isolation and all 52 control-loop scenarios passed at four test threads. `just test` now defaults to four concurrent scenarios, preserving concurrent clients inside each race test. Runtime deadlines were not relaxed.

## Limits

The initial fixture checks did not invoke a live model or remote Git. Discussion records operator comments, not model chat. Discovery is based on explicit goal context and backlog summaries; duplicate matching is lexical. Worktrees are retained. The trusted local worker is not sandboxed. No Linux check, external backlog, publication or delivery qualification.

## Authorized live operator trial · 2026-12-27

Working candidate on `change/complete-bounded-autonomy`, `just run --version` → `0.1.0-dev`, macOS, OpenCode 2.5.1. Created `examples/slotcheck` with a brief, a checked workflow and independent Python tests. Used the previously selected `niner/cx/gpt-6-luna` route in an isolated worker home with tools denied, lead enabled, and a one-search budget. Removed the authenticated worker home after shutdown.

- The mission created t1 and requested a choice at sequence 9. Stop completed at 13. `decisions discuss d1` left the question pending at 14. `decisions answer d1` selected integer minutes at 15. Restart at 17 led to delegation, analysis, review and completion at 28. The proposed title was only the product question, though the approved result included an algorithm. The reviewer noted unclear validation rules.
- The operator queued t2 with explicit validation rules at 31. The analyst returned Python source, the reviewer approved it at 42, and t2 completed at 43. Final stop at 45. SQLite recorded seven distinct sessions across discovery, two delegations, two analyses and two reviews, all on the requested route. `events --follow --after 13 --json` reproduced events 14–45 in order. Final status: two done, no active workers or pending decisions.
- The operator saved the reviewed source and checked that it matched t2 evidence apart from the final newline. `python3 -B -m unittest -v` in `examples/slotcheck` passed six tests, including 7,776 comparisons against an independent brute-force oracle. No live rework, throttling or forbidden tool attempt occurred. This trial demonstrates reviewed source generation with manual application and verification, not autonomous file delivery.
