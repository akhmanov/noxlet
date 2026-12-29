## 1. Operator grant and shared accounting

- [x] 1.1 Reproduce the baseline with fixtures and add failing CLI contracts for keyed creation, stopped inspection, refusal and prior-state handling.
- [x] 1.2 Persist finite series grants and immutable cycle lineage in SQLite. Verify receipt replay, conflicts and rollback without duplicate roots.
- [x] 1.3 Enforce one shared allowance at intake, reservation, retry, claim and dispatch. Test the four-launch example, concurrent requests, pre-spawn failure and unrelated work.

## 2. Progression and recovery

- [x] 2.1 Stage coordinator-only next, defer and finish with generation fencing. Prove plain text, stale requests and failed exits cannot create successors.
- [x] 2.2 Gate every claim on settlement and current eligibility. Exercise pending children, deliveries, stopped answers, failed descendants, pause, cancellation, deadline and cooldown.
- [x] 2.3 Restart before and after the successor transaction and after uncertain launch. Require exactly one successor, explicit reconciliation and no catch-up burst.

## 3. Reports and acceptance

- [x] 3.1 Expose operator inspection, member-scoped headroom and cursor-based local reports with coverage, hold reasons and one terminal record. Verify no model usage, even with no free slots.
- [x] 3.2 Rehearse a simulated week with two chosen outcomes, an offline answer, a restart and early closure. Check authoritative counts against attempts and event history.
- [x] 3.3 Review against `REVIEW.md`, document the CLI and recovery, run `just check` and record evidence. Require separate authorization and allowance for any live pilot.
