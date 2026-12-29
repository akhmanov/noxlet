## Why

In [L10 discovery](../../../.noxlet/backlog/locate-failed-deliveries.md), a returning operator could locate neither of two failed questions from verbose status alone. Matching by recipient or error is ambiguous, and attempt history includes a question since answered.

## What Changes

- Show the discussion and source message IDs on existing current failed delivery rows in human operator `status --verbose` so operators can inspect the right conversations in one inventory read.
- Preserve plain status, JSON, member responses, other rows and history. Add no content, action advice or execution behavior.

## Capabilities

### New Capabilities

- `failed-delivery-sources`: Identify the source of each currently failed delivery in verbose operator status.

### Modified Capabilities

None.

## Impact

Local trial only. Affects the status read and terminal rendering, existing CLI integration tests and `docs/cli.md`. No schema, protocol, permissions, dependencies or lifecycle changes.
