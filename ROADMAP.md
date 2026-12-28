# Delivery sequence

[Direct assignment](openspec/changes/route-tasks-to-team-members/tasks.md) and [member collaboration](openspec/changes/enable-member-collaboration/tasks.md) form the baseline for the [autonomous team trial](openspec/changes/dogfood-autonomous-team-development/tasks.md). The [change index](openspec/README.md) separates earlier iterations from the current scope. See the [current CLI](docs/cli.md) for the supported contract.

| Milestone | Demonstration |
| --- | --- |
| Local control loop | Two tasks, an offline answer and a restart without duplicated work. |
| Team and tasks | Inspect a Markdown/YAML team and assign work without a leader call. Pin profiles and preserve recovery and resource limits. |
| Portable configuration | Reuse existing Agent Skills and native definitions, with visible local overrides. |
| Communication | Use the same CLI for external and internal callers, with scoped permissions, addressed messages and separate conversations. |
| Delegation | Hand off a subtask, wait with one slot and resume after restart. Replace special goal and workflow protocols. |
| Decisions | Compare independent and ask-first requests, then revisit a decision with its original context. |
| Mixed team | Verify a second adapter without changing member identity or leaking session state. |

## First team trial

The [first collaboration trials](openspec/changes/enable-member-collaboration/evidence.md) verified individual handoffs and a file edit. The [five-member trial](openspec/changes/dogfood-autonomous-team-development/evidence.md) delivered a change from one assignment. To repeat the evaluation:

1. Copy the checked controller binary outside the candidate's build directory. Use a disposable source copy with the repository team, skills, tests and active change. Set a fresh `NOXLET_HOME` and point `NOXLET_TRUSTED_PROJECT` at the canonical candidate root.
2. Select local routes for all five members. Use `config validate` and `team --json` to check the default, permissions and limits. Verify the setup with fixture workers before authorizing real calls.
3. For an authorized implementation trial, provision the isolated worker home, select the [worker route](docs/cli.md#worker-route) and use `NOXLET_PROFILE=trusted`. Same-user tools are not a sandbox. Keep only the candidate available for edits. The coordinator uses no tools; specialists share the candidate one at a time.
4. Submit one `task` with the outcome, allowed files and acceptance criteria. Use the frozen binary for `start`, `report --json`, `decision list --json` and `stop`. Count child runs and coordinator resumptions, including failures. Check that the supervisor stopped before removing temporary state.
5. Review the diff, reproduce the regression on the base, and run the candidate checks independently. Record member routes, usage, interventions and gaps in the owning change. Never copy credentials or raw transcripts into the checkout.

## Next backlog from the trial

1. **Show partial outcomes in `report`.** The root finished but a child timed out after writing files. Surface failed attempts and unresolved checks alongside the final result. Test with a fixture that writes a file and hangs, followed by an independent verification. Never turn a later success into a successful earlier attempt.
2. **Measure and reduce repeated context.** The architect and reviewer each reported over 60,000 input tokens for one small change. Separate observed usage from missing usage per attempt. Compare a compact handoff against the same acceptance cases before changing prompt assembly.
3. **Make verification independent of the working copy.** Give the tester a read-only baseline binary or fixture snapshot inside the candidate. Verify red/green behavior and JSON parity without temporarily undoing edits. Repeat with a restart between implementation and verification and track how many coordinator turns are needed.

## Before public release

Choose a license, verify package ownership and document supported platforms and adapter versions. Verify installation in a clean environment before publishing commands.
