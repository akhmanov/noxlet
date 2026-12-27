## Why

FIFO cannot tell an urgent analysis from routine work or identify a product choice before execution. Let an operator opt into a lead that prioritizes local tasks, assigns a specialist, or asks the operator, then goes idle.

## What Changes

- Add operator-selected lead mode to the existing supervisor. Keep ordinary queue execution as the default.
- Give the lead a bounded snapshot of eligible work and applicable answers. Accept only a typed assignment, question or idle result. Record the choice and a short operator-facing justification.
- Enforce one shared slot, revision checks, durable wakeups and recovery. Expose activity and outcomes through existing status, workers, events and decisions.
- Scope this first milestone-two change to trusted local analysis. Recurring discovery missions, multi-step workflows, independent review/rework, decision discussion, worktrees and timed provider probes are separate outcomes.

## Capabilities

### New Capabilities

- `bounded-lead`: opt-in, event-driven triage and delegation of existing local tasks.

### Modified Capabilities

None. The first local loop is implemented but not yet archived.

## Impact

Add a transactional SQLite upgrade and extend the Rust supervisor, OpenCode adapter and CLI views. Lead mode incurs an extra model call per triage round on the explicitly selected route. No new service, external writes or provider fallback.
