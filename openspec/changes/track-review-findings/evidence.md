# Review findings and recovery · 2026-12-27

Working tree on `change/track-review-findings` (base `3e8548c` plus the uncommitted initiative delivery change). Local macOS, fixture workers, isolated SQLite databases and Git checkouts.

## Observations

Final `just check` passed with default concurrency: rustfmt, Clippy with warnings denied, 88 control-loop tests (11 new recovery scenarios), nine project tests and seven strict OpenSpec validations. Earlier runs intermittently timed out probing new fixture executables or waiting for multistep Git/Python scenarios. The suite now shares one executable fixture with isolated project state and uses a bounded 25-second scenario deadline. Runtime deadlines were not increased. Adapter errors identify the failed probe without exposing its output.

- Before implementation the new multi-item verdict failed as `invalid_payload`; exhausted tasks failed instead of presenting a decision. A reviewer now verifies F1 and leaves F2 open, with evidence for each. After shutdown the developer receives F2 and the same checkout. A fresh reviewer verifies F2 before the local commit. Approval without required verification fails before publication.
- Traced `decisions answer` through the conditional update, task transition and committed events. A discussion, invalid answer, second answer and late lead recommendation cannot grant work. An injected event failure rolls the entire restart back. A second failed check after `continue` asks again. `stop` ends the task; `restart` preserves the old directory and reopens prior fixes for a new candidate.
- A changed checkout is refused before dispatch. A changed instruction after offline consent invalidates open findings and requires a fresh restart or stop decision. A forced rollback after Git publication initially left the review item open on reconciliation. Verification is now recorded alongside pending publication and applied with the receipt, including stopped recovery.
- Changing the instruction after choosing a fresh restart previously caused a missing-candidate error during dispatch. A regression now verifies that the operator gets a new guidance question when there is no retained candidate to continue.
- Tested schema 8 migration on a disposable SQLite backup of the actual finance trial. The approved t1 and usage were preserved. The last QA feedback on t2 became F1; the same tree `dfa3ff59793369d2599201f4e20c48fff2e4ab81` was held for `continue`, `restart` or `stop`. The original DB remained at schema 8. No live calls, credentials or application changes were needed.

## Limits

The operator controls each additional cycle. Lead recommendations can suggest clarification or splitting work but cannot rewrite dependencies or switch models. The runtime validates gate, IDs and evidence presence; it cannot establish the truth of arbitrary written evidence. QA execution still targets Python CLI probes. No historical text absent from the source database is reconstructed. The finance goal remains unaccepted.
