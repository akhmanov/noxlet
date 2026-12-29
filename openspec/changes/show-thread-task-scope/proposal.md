## Why

Swapping the targets of two corrections leaves the discussion indistinguishable to a returning operator. The [cycle 1 initiative](../../../.noxlet/backlog/identify-task-notes.md) asks for one read that identifies the original assignment without matching messages to the event log.

## What Changes

- Show the recorded task ID beside each scoped post in human operator `thread show ID --verbose` only.
- Preserve ordinary posts, default text, JSON, member context and execution. Document what the ID establishes.

## Capabilities

### New Capabilities

- `thread-task-scope`: Identify task targets in verbose operator discussion history.

### Modified Capabilities

None.

## Impact

Operator thread read and rendering, CLI regression coverage and CLI reference. No new flags, dependencies, storage or permission changes.
