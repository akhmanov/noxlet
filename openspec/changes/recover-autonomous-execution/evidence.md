# Delegated recovery verification — 2026-12-29

Candidate: working tree on `change/recover-autonomous-execution` at `a1806e9`, including the preceding bounded-cycle implementation, schema 19. The offline checks used isolated fixture workers. The separately authorized L12 trial below used existing subscription routes. Neither integrated the L11 patches.

## Independent offline replay

Copied `target/debug/noxlet` to a temporary controller outside the fixture candidate. Ran `RECOVERY_SERIES` on `test/fixture`, one slot, nine launches, one-hour deadline. Compared machine reports and exclusive `--after` replay with a separate read-only SQLite connection after shutdown. The first setup omitted member instructions and was refused before intake; the corrected run produced:

| Job | Owner | Observed outcome |
| --- | --- | --- |
| t1 | owner | Delegated, resumed and chose the next cycle. Project inspection and a recovery grant did not confer ownership of t3. |
| t2 | lead | Issued an independent pair, returned on both, replaced t3, inspected t5 and accepted it. Three launches. |
| t3 | check | `provider_error`, failed generation 1 retained. |
| t4 | tester | Passed once. |
| t5 | check | Fresh replacement succeeded. Record r1 belongs to lead for t3 generation 1. |
| t6 | owner | Finished the second cycle. |

Exactly one `recovery.replaced` → `cycle.resolved` → `cycle.advanced`, in that order. Report 1: `recovering`, report 2: `finished`, both `operator_required: false`. Nine runs, zero active workers after stop. No rescue or repeated test. This reproduces the L11 settlement failure pattern, not the original provider timing or real model judgment.

## Boundary review and checks

- Traced `task replace` and `task accept` through caller validation, receipt replay, assignment and revision checks, admission, worker exit, decision insert, report and successor creation. Reproduced and closed unlinked reissue, changed retry input, partial provider stream, withdrawn grants, stale manager status, duplicate operator retry and lost uncertainty after a bad exit. Stopped `cycle resolve` remains covered separately.
- `just check`: formatting and Clippy clean; 131 control-loop tests (16 recovery, 14 bounded cycles) and 19 project tests passed; all 41 strict OpenSpec validations passed. `git diff --check` clean. Checked compiled `task replace`, `task accept` and `fail` help.
- `python3 scripts/rehearse-company.py`: 24 scripted launches, including refusal, corrected revision, independent testing and review, interruption and assisted check. Stopped cleanly. The candidate roster grants CTO → reviewer and CPO → researcher only.
- An isolated numeric 503 on a text-only child used four launches including one retry and one parent return. A second failure or insufficient capacity escalated. After a simulated crash before retry claim, only the unchanged, still-authorized case launched. The writer fixture left its artifact and was not repeated. Uncertain effects and lost owners require reconciliation even when the cycle is paused or the supervisor has not restarted.

## L12 · Live delegated recovery

**Passed the bounded read-only exercise.** One submission, two cycles, no rescue, no pending decision and no second operator submission. 344 seconds from intake to verified stop. Nine of twelve launches charged: eight forwarded to OpenCode, one deliberately failed before provider dispatch. A launch is not a count of provider requests.

### Scope and controls

The Founder authorized one hour, at most 12 launches including failures and returns, existing subscription, one injected reviewer failure and an isolated read-only assessment. The operator supplied the scenario, expected recovery path, constraints and compiled operator help/refusal captures. The CEO selected the exact verification question and follow-up. No product implementation, integration or publication was authorized. The macOS trial used a pinned controller, empty project state, a separate Noxlet home, one slot and a temporary adapter that allowed only four roles on their assigned routes. A macOS sandbox denied candidate writes; a preflight write probe was refused. `cycle create --key L12-recovery --to ceo --for-hours 1 --max-runs 12 --report-every-minutes 5 --body-stdin` returned `c1`, `th1`, `t1`. The supervisor ran with `--trace`.

| Identity | SHA-256 |
| --- | --- |
| Controller and candidate CLI | `52344f28eddf30b64ad9504a6fbded72854f57d831ccb9efadb1d854c8a1da6c` |
| Candidate manifest, including local probe captures and binary | `7ab42e491e6d1fc5fb6f274bed58117e3b18d0f2d6f953376ad7c449fad76939` |
| Shared marker `src/recovery.rs` | `7e949346553d75e953736544fe70e05dfa648bc8cb42b59cb551891d498d01ec` |

### Receipts and accounting

| Task | Member | Generations and measured seconds | Result |
| --- | --- | --- | --- |
| t1 | CEO | 1: 42.325, 2: 46.084 | Asked CTO to verify caller authority, waited on t2, checked disposition and chose `cycle next`. |
| t2 | CTO | 1: 44.912, 2: 36.102, 3: 47.506 | Waited once on t3 and t4, then on t5. Verified the evidence and accepted it in r1. |
| t3 | tester | 1: 18.852 | Verified member help and supplied operator captures on the frozen marker. No repeat. |
| t4 | reviewer | 1: 0.081 | One planned `provider_error` before dispatch; no verdict. Failed generation preserved. |
| t5 | reviewer | 1: 58.190 | Fresh review of the caller checks on the same marker. PASS within that scope. |
| t6 | CEO | 1: 46.193 | Chose to check how to distinguish resolved failure from pending work; finished the series. |

OpenCode 2.5.1; CEO, CTO and reviewer used `niner/cx/gpt-6.3-astra#high`, tester `niner/cx/gpt-6.2-sol`. Worker time 340.245 seconds across nine attempts. Eight streams reported 257,902 input tokens, 6,880 output tokens, 87 steps and 79 tool events. The injected failure has no token data. No quota or monetary inference.

Event order: `task.failed` 22, `recovery.available` 23, `recovery.replaced` 29 (t4 → t5), `cycle.resolved` 40 (CTO, t4 generation 1, r1), `cycle.advanced` 50 (t6). Snapshot cursors 25, 53 and 57 showed `recovering`, `active` and `finished`, all `operator_required: false`. No manual retry, resolution, prompt correction or intervention after submission other than planned fault injection and final shutdown.

### Independent checks and limits

After stop, a separate read-only SQLite connection verified integrity, run identities, waits, attribution, event order and zero operator questions. CLI report replay after the first cursor matched the stored suffix. The adapter ledger, not the elapsed time alone, establishes the pre-dispatch failure. Repeated both operator commands against disposable state: exit 1, `member_required`, no database created. Confirmed the source marker in all four verification and follow-up results, byte-identical candidate files, unchanged manifest, zero workers and no surviving trial processes.

The CEO's follow-up was reproducible: `status` still counts one failure and `task list` does not identify settlement. `task show t4` points to t5 and r1; `task show t5` shows the reverse link and verdict; `decision show r1` names CTO and the accepted evidence. This is a discoverability gap, not a reason to retry. The trial did not measure unprompted recovery discovery, a real provider outage, uncertain writes, or sustained autonomy.

`recovery: review` is a trusted role contract. The manager must verify the frozen project revision and the substance of the verdict. Runtime checks cover assignment instructions and linkage, not filesystem immutability or semantic equivalence. The grant does not authorize integration or release.
