# Terminal and first-use verification

Candidate: working diff from `6755b55`, macOS ARM64, 2026-12-28. The installed binary and the separate overnight trial were not used as candidates.

## Team trial

External coordinator, frozen controller SHA-256 `5cc2f75c36540f679a5e28cb73ba403769d8a6072cb7961d9d8c878e0a90ca5f`, disposable source copy and separate `NOXLET_HOME`. Direct assignments through Noxlet with `tester` dependent on `developer`, one slot, one call per task. Both used OpenCode `niner/cx/gpt-6.2-sol` with trusted project tools. The controller stopped after both finished; no retries or mid-run interventions. Temporary worker home and controller state were discarded.

| Assignment | Seconds | Steps / tool calls | Input / output tokens | Cache read |
| --- | ---: | ---: | ---: | ---: |
| `t1` developer: first-use implementation and races | 292.275 | 34 / 33 | 105622 / 11948 | 820315 |
| `t2` tester: independent inspection and project tests | 199.912 | 32 / 31 | 106213 / 7773 | 779707 |

The adapter reported zero cost, not a billing verification. The developer exceeded the requested four-minute target; a prompt deadline is not a runtime limit. The tester reported two passes of the 14 candidate project tests, but also found first-use side effects on failed operations, failure to stop after replacing the marker with a directory, and acceptance of version-only databases. The external coordinator reviewed and integrated the three candidate files, addressed those findings, and implemented presentation and follow handling. The team did not review those later edits.

## Independent checks

- Reproduced the old unaligned roster and the follower timeout on an in-memory reader. `log --follow --after 0` now observes the initial `task.queued` at sequence 1. A separate live `decision subscribe --json` started before the first write received `decision.requested` at sequence 2 without a cursor. Both listeners left state absent until intake.
- Inspected first-write transactions and tested eight competing submissions plus a reader with and without explicit `init`. Each receipt matched a durable task. Rejected initial task, message, subscription, answer, unschedule and preference operations publish no database. A failed write may leave empty parent directories. Final review caught a missing `eligible_jobs` view: reproduced successful intake on the incomplete database, then verified refusal of both intake and startup with no jobs added. Validation checks version, required tables, the scheduling view and pending-question index, not every column or SQLite integrity.
- Traced first supervision racing intake through a real SQLite queue and local fixture worker, observed one attempt and `checked` in the reopened report, and verified status and shutdown with the marker replaced by a directory. No provider is needed for these checks.
- Compared 19 parsed JSON responses against the frozen controller on one populated schema-16 queue, including team and configuration, status, tasks, decisions, threads, workers, reports, full and filtered logs. All matched, also with `--verbose` on the candidate. Machine stream and caller-boundary tests ran in the full suite.
- Pseudo-terminal checks at 32, 52, 80 and 120 columns: stacked and tabular team, member sources, status, Cyrillic and wide-character titles, task list/detail, approval, report, error and log. Checked line widths, ANSI on a capable terminal, `NO_COLOR`, `TERM=dumb`, and undecorated JSON. Checked the release binary against the actual configured checkout: five members, stopped, empty, no `state.db` created.
- `just check`: formatting and Clippy clean, 85 control-loop and 16 project tests passed, 24 strict OpenSpec validations passed. `just --command cargo build --release --locked --offline` succeeded. No Linux build, packaging, power-loss simulation or independent new-user trial for this diff.
