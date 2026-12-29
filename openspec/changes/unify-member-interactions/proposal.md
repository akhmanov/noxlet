## Why

In [L01–L03](../establish-autonomous-company/evidence.md), an operator relayed project state and rescued useful work after a rejected delegation and a rejected final answer. A member should be able to inspect its work, ask for help, delegate a detailed assignment, correct a refused operation and finish in ordinary language without encoding control flow in its final answer.

## What Changes

- **BREAKING** Replace the model-authored terminal JSON protocol with explicit member operations and plain final text. Keep machine-readable adapter streams and CLI `--json`. A JSON example in a report is content, never a command.
- Use one CLI with caller-aware help, shared syntax and per-operation authorization. Extend the existing attempt-scoped channel. Expose identity, available operations, scoped tasks, discussions, decisions and usage. Distinguish the root's run limit from any operator-provided allowance and unknown provider quota.
- Separate short labels from multiline briefs and preserve complete bounded results. Validate commands while the caller can still correct them. Support explicit result submission, deferral to a child or answer, and a safe path for rejected output without replaying work.
- Preserve single-slot handoffs, including a child that needs operator input. Make approval recipients and the path back to the original task visible in the terminal.
- Update the repository team, workers, built-in member guidance and rehearsal together. Coordinators request `tools: project` and require separate operator authorization. `tools: none` is for plain text respondents.

## Capabilities

### New Capabilities

- `member-command-access`: authenticated operations, scoped visibility and execution profiles.
- `member-work-lifecycle`: durable briefs, receipts, output, waits and recovery across attempts.
- `decision-follow-through`: link an operator answer to the assigned member, task and parent in human output.

### Modified Capabilities

None archived. Replace conflicting historical worker behavior in this change.

## Impact

Public member protocol and CLI, adapter prompts, project policy, SQLite, supervision, reports, decision rendering, skills, fixtures and documentation. Current operator commands remain usable; document additive fields and incompatible worker/state changes. This is one change with an end-to-end acceptance scenario. It does not authorize live trials, delegation to the company, Git publication or a new release.
