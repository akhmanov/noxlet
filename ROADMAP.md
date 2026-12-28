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

The [accounting comparison](openspec/changes/observe-team-run-costs/evidence.md) exposed failed attempts and partial usage. The [adapter trial](openspec/changes/measure-adapter-overhead/evidence.md) measured the direct baseline, optional context and one saved coordinator turn for a known dependency. Remaining questions:

1. **How much context was cached?** Evaluate separate step and cache counters in `report` with incomplete observations, keeping old queues readable. A drop in reported input alone can hide a large cache read.
2. **Why was a response rejected?** Reproduce the explicit-skill payload failure with a local fixture before changing the protocol. Distinguish invalid JSON from an invalid field without retaining raw model output.
3. **When does coordination help?** Compare narrow and broad review inputs on a realistic change with the same independent checks. Count operator interventions and missed issues alongside launch counts.

## Before public release

Choose a license, verify package ownership and document supported platforms and adapter versions. Verify installation in a clean environment before publishing commands.
