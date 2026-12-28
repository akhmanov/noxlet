## Why

In the five-member trial a successful root task concealed a timed-out implementation attempt, and one missing observation obscured a whole member's usage. The operator needs to see these exceptions, measure the context Noxlet sends and compare the cost of different handoffs.

## What Changes

- Extend `report` with failed attempts grouped by request, unresolved work and per-attempt usage, including delivery jobs. Preserve known subtotals when totals are unknown.
- Measure the actual size of each launched prompt without retaining prompt bodies. Remove redundant message text already present in the same input without relying on a native session.
- Compare equivalent handoffs with a pinned baseline and give an independent verifier access to both versions. Measure coordination overhead separately from prompt size.

## Capabilities

### New Capabilities

- `run-accounting`: inspect attempts, request exceptions and partial usage across retries and restarts.
- `compact-handoffs`: preserve discussion context with a single copy of each addressed message or correlated reply.

### Modified Capabilities

None archived.

## Impact

`report` text and JSON, worker launch metadata, prompt assembly, fixture coverage and team evaluation. No new provider, quota policy, workflow protocol or database reset.
