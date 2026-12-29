## Why

Even with all send receipts, the returning [library coordinator](../../../.noxlet/backlog/identify-queued-deliveries.md) needs two discussion reads and a manual join to identify three queued deliveries before a project-wide start. Status reports the count but gives no pointers.

## What Changes

- Let an operator inventory every queued delivery in one human `status --verbose` read, with delivery, discussion, message and recipient together.
- Document what queued means and test that the inventory matches the count without adding message content or changing the queue.

## Capabilities

### New Capabilities

- `queued-delivery-visibility`: current project-wide delivery pointers in verbose operator status.

### Modified Capabilities

None.

## Impact

Additive human display only: existing status snapshot, CLI dispatch, rendering, integration tests and CLI reference. Preserve default, machine and member responses. No change to storage, permissions, dependencies, supervision or dispatch.
