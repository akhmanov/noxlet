## Why

[L08](../establish-autonomous-company/evidence.md#l08-company-observability-and-efficiency-audit--2026-12-29) found repeated handoffs and large command responses invisible in aggregate token counts. Operators and team leads need to distinguish these costs before changing workflows.

## What Changes

- Add `start --trace` and focused `report` views for prompt composition, steps, member operations and efficiency. Support task and member filters and machine output.
- Preserve existing report scope and ordinary response size. Keep only bounded, content-free measurements, with missing data explicit.
- **BREAKING** Replace development state with schema 18 for queue timestamps and trace storage. Keep old state with its matching binary.

## Capabilities

### New Capabilities

- `execution-observability`: inspect measured execution without reading raw model or tool traffic.

### Modified Capabilities

None archived.

## Impact

Supervisor, member channel, worker parsing, SQLite, CLI and documentation. No external collector, new dependencies, billing estimates or automated process changes.
