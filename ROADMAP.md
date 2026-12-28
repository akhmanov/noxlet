# Delivery sequence

Evolve the existing runtime in working increments. [Direct assignment](openspec/changes/route-tasks-to-team-members/tasks.md) comes first, then [member collaboration](openspec/changes/enable-member-collaboration/tasks.md). Earlier unarchived proposals describe previous iterations; the unfinished finance trial is historical evidence, not a requirement to restore Git integration. The [current CLI](docs/cli.md) describes the supported contract.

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

The repository team has an architect, developer and reviewer. Use a frozen controlling binary, disposable project and isolated worker home. Start with fixtures; live calls require operator authorization. For analysis, supply facts directly and deny project tools. For implementation trials, give the writer a separate candidate and verify the resulting diff independently. Record calls, interventions, blocked work and outcomes in the owning change. See [the collaboration trials](openspec/changes/enable-member-collaboration/evidence.md).

## Before public release

Choose a license, verify package ownership and document supported platforms and adapter versions. Verify installation in a clean environment before publishing commands.
