## Why

After raising a writer's timeout, an operator needs to know which queued assignments still carry the old ceiling before restarting. `team show` reports configuration, ordinary human task detail omits the cap, and an omitted JSON assignment timeout implicitly means 300 seconds.

## What Changes

- Show each assignment's pinned timeout cap in seconds in human operator `task show ID --verbose`, including the default.
- Document how to distinguish that ceiling from the current setting and an acknowledged launch limit.

## Capabilities

### New Capabilities

- `assigned-timeout-visibility`: Identify the assigned ceiling by task ID without starting the queue.

### Modified Capabilities

None.

## Impact

R1 display change in `src/ui.rs`, existing CLI tests and the CLI and operator guides. No change to concise or list output, machine contracts, state, authority, launch policy or dependencies. See the [operator scenario](../../../.noxlet/backlog/inspect-assigned-timeout.md) selected in L14 c1/t1 r1.
