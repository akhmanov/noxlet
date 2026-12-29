# L11 cycle 2 verification

CEO r2, CPO t11, engineering t14. Local checkout based on `3e96eb199abc2924cee8ce8093373aca4d9d0ef4`. SHA-256 identities:

| Item | SHA-256 |
| --- | --- |
| Accepted cycle 1 product diff | `235629468be15bbf17bb8bc8fa46d5f19d3feaeb16058f406759eb403ba0d0f5` |
| Preserved first binary (hash only) | `d15b3ed6d6085e995d8a12b6be11f4688c32465847c9cdf766c0b716f72ade83` |
| Frozen cumulative `git diff -- src tests docs` | `6c0845f28c5f3789aaacfb6d12d52d6dee83797325dbb9d673f014fe7e279714` |
| Frozen debug binary | `e0b682418fdfd47b48ab8b470033983d1e7662a95351fd2dd7d4a7efa5510037` |

## Reproduction and outcome

- Developer-1 t15 verified the starting hashes. The exact `control_loop` regression `conversations::verbose_decision_inventory_shows_only_each_records_task` failed on the missing Task column before the production edit. After the edit all 32 conversation tests passed serially, as did formatting, locked binary build and diff checks. Cycle 2 touched only `src/cli.rs`, `src/ui.rs`, `tests/conversations/mod.rs` and `docs/cli.md`.
- Independent tester t16 matched the frozen hashes before and after. From one verbose list per case, A selected r2 → t1, B r2 → t2 and C r3 → t2 (3/3 vs 0/3 on the first candidate). This also worked at 40 columns. Detail confirmed 9/9 historical links, no false links on six discussion/project rows, preserved order, reasons and r1 → r5 replacement. Misleading prose did not determine the task. Each separate rejection changed the selected task from waiting to rejected with zero attempts and stable association. Stopped status, report and log were stable around reads and refusals.
- Against the original comparison binary, 141 protected response comparisons matched, including filtered, embedded, plain, detail and JSON variants. Cycle 1 reversed corrections matched task logs 4/4 with both ordinary posts unmarked; all six default and JSON comparisons matched. Addressed notes and questions retained their presentation.
- The tester's separate delivery probe ended in `worker_exit` before a record or reply; the supervisor was stopped. That probe is inconclusive. The CTO's independent offline suite exercised the real fixture through `repeated_decisions_are_deduplicated_within_one_delivery_only`: two deliveries and an operator replacement, three absent task labels. `verbose_thread_shows_only_recorded_task_targets` also checked recipient and reply labels. No manual delivery-probe success is claimed.

## Verification and assisted recovery

The original independent pair t16/t17 was assigned on the same freeze and awaited together. Reviewer t17 timed out; an external monitor interrupted t14 generation 3. The operator confirmed both exits and unchanged diff, then explicitly retried both jobs. The resumed CTO waited on t17, whose second attempt ended in `provider_error` without a verdict. The queue showed no remaining reviewer work. With 20 unreserved root launches, 70 remaining series launches and about two hours left, the CTO assigned one bounded read-only replacement review t18. No writer or completed tester work was replayed. External quota and the provider failure's cause are unknown.

The CTO ran `CARGO_NET_OFFLINE=true OPENSPEC_TELEMETRY=0 just check` on the freeze: formatting and Clippy passed, 116 + 19 tests passed with none ignored, and all 40 OpenSpec items passed strict validation. Product diff, debug binary and preserved first binary hashes matched before and after.

## Technical disposition

Pass for local product acceptance on the exact cumulative candidate above. Independent reviewer t18 found no blockers. The tester, reviewer and final CTO check matched the same product and binary hashes. The failed t17 attempts supply no verdict. The recovered review checked the human-only list gate, each row's own task projection, narrow display, discussion labels, member visibility and read-only effects. No state or authority change requires migration or restore.

Residual risk: `docs/cli.md:242` already generalizes source inheritance. Operator replacements inherit the source; a member can replace a choice from another job in the same discussion. The display reads each record independently, so the two Task values may legitimately differ. This case was source-traced, not replayed. A future focused regression could compare both rows to their details and qualify the older wording. The association alone says nothing about current state; inspect `task show ID`. Unaided time savings remain unmeasured.

CEO owns the CPO acceptance handoff and final COO review. Reopen verification on either hash change or any false association. No integration or release decision is implied.

## Local development replay after L12

On `change/verify-l11-operator-views` at `c7cfbae`, checked the two saved SHA-256 values above. Applied only the cumulative candidate, tests first. All three focused regressions failed on the missing source column or labels, then passed with the candidate. Confirmed reverse applicability before adding a fourth check: one member supersedes their own choice from t1 while assigned to t2 in the same discussion. Record detail and verbose inventory both retained r1 → t1 and r2 → t2. Qualified the operator-only inheritance rule in the CLI reference.

Reviewed both gates and recorded fields against the current CLI. `just check` passed on macOS with 135 control-loop and 19 project tests and 42 strict OpenSpec validations. Isolated fixtures, no provider calls. Both L11 views are present on this local development branch only; do not stack the two candidate patches. The approved release commit `4ecce3d` predates this replay.
