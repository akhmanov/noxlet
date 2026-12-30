# L14 c1/t23 · distinguish-cycle-history

CEO r5, CPO m17, CTO m18 and COO m14. CTO t26 confirmed HEAD `fa81eef2ee1e66ddcc9a414788166c818e7c4ab5` plus accepted r2/r4 cumulative `git diff -- src tests docs README.md | shasum -a 256` = `56c80eb2204616a0c3d4a4385c08db4a9488a1359ab174714b503e20ad0b290e`. Member status at preparation: 39/60 charged, one reserved return, 20 unreserved, no failed jobs. Provider quota unknown.

L11 t17 had different errors across its two failed generations. The same-error replay is a controlled discrimination test, not a reconstruction or evidence of actual misuse. `openspec validate distinguish-cycle-history --strict --no-interactive` passed before assignment.

## First candidate

Developer-1 t27/1, 282.059 worker seconds, one acknowledged launch on `niner/cx/gpt-6.2-sol`, no retry or operator intervention. CTO inspected the receipt and diff. Changes relative to r4: `src/ui.rs`, `tests/recovery/mod.rs`, `docs/cli.md`. Cumulative SHA-256 `ae748eb5c640f196b056b9dfd420a7880fd7aad7029349cb3f1acd198e028236` independently matched.

Writer reproduction and reader probes (read the human lines before comparing JSON):

```sh
just --command cargo test --offline --locked --test control_loop -- stored_cycle_history --nocapture
just --command cargo test --offline --locked --test control_loop -- manager_replaces_failed_review --nocapture
```

After fixing two test compilation errors (SQL parameter type and JSON comparison), t27 observed three indistinguishable `t2 · failed` labels and, separately, `Recovery belongs to t1; keep the supervisor running.` after settlement. Both red before the renderer edit. Both green afterwards; writer reported 20 focused passes including cycles and live recovery, formatting and diff checks clean.

Pre-freeze comparison (m14): recorded failed t2 generations 1/1/2 now match human labels, 1/2 after sequence 1. Queued x3 retains generation 1 without a new launch claim. Zero is unclaimed, missing/null unknown. The guide distinguishes these cases. No change to log or current snapshot. The injected held/draining combination exercises rendering only; `cycle.rs` does not persist a draining final report. In the actual recovery fixture historical ownership points to t1, live c1 is finished with t2 #1 replaced by t3 (r1), and genuinely recovering show/list still advise supervision.

## Technical disposition: PASS, freeze 1

Frozen 2026-12-30 04:35:49 UTC at `ae748eb5c640f196b056b9dfd420a7880fd7aad7029349cb3f1acd198e028236`. CTO t26 inspected both direct receipts and their attempts after one `yield --after t28,t29`. Both generation 1, done without errors, same HEAD and hash before and after. Times below are from freeze to each reported verdict, distinct from worker duration.

- Reviewer t29 (`l14-history-review-f1`, `niner/cx/gpt-6.3-astra#high`): PASS at 04:37:59 UTC, 130 s wall, 121.929 worker s. Traced recorder, exclusive cursor read, machine bypass and human output. No blocking findings. Integer report sequence separates stored snapshots from live show/list. Nonblocking gap: only c1 in the pointer fixture; code uses the actual snapshot ID. A future c2 regression case would guard against hardcoding.
- Tester t28 (`l14-history-test-f1`, `niner/cx/gpt-6.2-sol`): PASS at 04:39:00 UTC, 191 s wall, 196.898 worker s including response completion. Both reader probes above plus the following checks passed (eight tests total). Human history identified 3/3 observations, two distinct failed generations, correct suffix after 1 and empty after 3. Stored JSON, timestamp, error and effects agreed. Event log and current cycle state stayed unchanged; no database byte comparison. Live settlement showed five charged, five acknowledged and zero reserved. Live recovering guidance remained actionable. Five prior-outcome checks passed.

```sh
just --command cargo test --offline --locked --test control_loop -- queued_replacement_rechecks_grant
just --command cargo test --offline --locked --test control_loop -- verbose_task_shows_pinned_timeout_cap workspace_hold_ inspection_refuses_non_writers inspected_child_releases_only
```

Tester could not reconstruct the earlier diff conclusively. Reviewer and CTO independently recovered the exact r4 baseline hash above in memory, excluding only t27 hunks and accounting for changed offsets and blob IDs. No candidate drift. `just check` passed: formatting, Clippy with warnings denied, 165 control-loop and 23 project tests (188 passed, zero ignored), 51 strict OpenSpec validations. `git diff --check` passed. CTO verified the cumulative product hash again after the gate. Human display only; no changes to persistence, recovery authority, queries or machine output.

Six technical launches including three CTO turns, no correction, retry or rescue. At t26/3, five measured technical launches totaled 871.109 worker s; nine measured root launches totaled 1,120.374 worker s. Final CTO duration and later acceptance/closure were not yet measured. Root charged 10, series 44/60, one reserved CEO return and 15 unreserved. First-freeze technical target met; this observation does not establish causality or operator time saved. CEO to commission CPO reader acceptance on the unchanged hash and verify receipts. No integration or publication decision.

## Local acceptance · CEO r6

CPO t30 independently ran both reader probes above and read human output first. All 3 observations matched the subsequent JSON comparison: t2 generation 1 twice, then generation 2, two distinct failed generations. Cursor replay after 1 retained 1 and 2. No JSON, task detail, guide or help was needed for identity. The queued delivery and unknown or unclaimed neighbors did not add failures. In the separate worker fixture, one current `cycle show c1` confirmed the historical replacement and finished state. No retry, restart or operator assistance was needed. JSON remains useful for scripts but does not fix stale human instructions.

CEO checked r5, t26–t30, member reports and HEAD. The cumulative product SHA-256 after acceptance remained `ae748eb5c640f196b056b9dfd420a7880fd7aad7029349cb3f1acd198e028236`. No dissent. CPO knew the expected pattern; this was not a blind trial. No measured time saving or avoided incident. CPO's next observation is an unaided returning operator, ideally reviewing repeated editorial fact checks. Reopen if history still prompts obsolete action or requires JSON to identify the generation.

COO m14 comparison: including t26/3, technical work took 997.293 summed worker seconds in six launches versus 1,680.300 in eleven for t11. The first freeze passed with the additional state comparison. Different scenarios limit attribution. Keep that check with the writer rather than adding a coordination turn. CEO's first three turns took 156.807 seconds; 12 of 13 root launches totaled 1,385.695 worker seconds, excluding this closing turn. The three roots used 15, 19 and 13 launches. All 47 were acknowledged. With 13 left, another clean root of this size would leave no room for a correction and fresh verification. CEO closed local assessment with r2, r4 and r6; no integration or release authorization.
