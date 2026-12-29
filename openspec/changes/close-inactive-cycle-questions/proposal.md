## Why

An operator returning to a cancelled or expired grant can be prompted to answer a question that cannot resume work. Pending counts and instructions should distinguish that history from a decision the operator can still make.

## What Changes

- Exclude unanswered questions on closed grants from live decision queues, status counts and new cycle snapshots. Keep individual details readable with a closed state.
- Refuse discussion of a closed question, preserve answer fencing, and leave paused grants answerable.

## Capabilities

### New Capabilities

- `cycle-question-lifetime`: actionability follows the grant while the original question remains inspectable.

### Modified Capabilities

None archived.

## Impact

Operator reads, question discussion, CLI reference and isolated integration tests. No migration, automatic answer, task state change or model call.
