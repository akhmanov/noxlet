## Why

One worker launch can span multiple model steps and a large cache read. A failed payload currently gives no clue whether JSON parsing, the response shape or a field constraint failed. Operators need both measurements and safe diagnoses before comparing execution routes.

## What Changes

- Extend `report` with step, tool and cache counters per attempt, member route and root request. Keep unknown data distinct from zero.
- **BREAKING** Replace new `invalid_payload` failures with stable, more specific codes. Keep strict parsing, exit checks and existing historical events.
- Evaluate an isolated no-tool direct request on the authorized Sol route against the existing adapter. Treat this as a feasibility trial, not a shipping adapter.

## Capabilities

### New Capabilities

- `worker-observability`: inspect measured work and rejected outcomes without exposing raw output.

### Modified Capabilities

None archived.

## Impact

Worker parsing, run observations, reporting, fixtures and documentation. No schema reset, new dependency or change to authority, grants or retry policy.
