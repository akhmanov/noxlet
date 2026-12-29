## Why

In [L12](../recover-autonomous-execution/evidence.md#l12--live-delegated-recovery), a coordinator saw a failed task after its replacement had been accepted. Status and the task inventory could not distinguish that outcome from an unresolved failure without three more lookups.

## What Changes

- Show how many current failed tasks have accepted replacements in operator and member status.
- Identify the replacement and acceptance record on the failed row of both task inventories. Preserve the actual failed state and existing visibility rules.

## Capabilities

### New Capabilities

- `recovery-inventory`: explain settled failures at the first inspection.

### Modified Capabilities

None archived.

## Impact

Read-only CLI, member channel, documentation and offline tests. No changes to permissions, settlement, admission or schema.
