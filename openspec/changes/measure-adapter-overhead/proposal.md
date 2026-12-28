## Why

The last verifier received 1,340 bytes from Noxlet but reported 22,199 input tokens over a tool-using run. We need to distinguish adapter overhead, optional context and coordination before tuning defaults.

## What Changes

- Compare direct OpenCode, an identical replay of a Noxlet prompt and a normal Noxlet task under one authorized route.
- Measure tool availability and use, project instructions, skill metadata and activation, fresh and resumed sessions.
- Compare a coordinator with explicit dependencies for a known two-step assignment. Verify the actual outputs, not just exit status.
- Document measured guidance for selecting context and team routes. Keep measurements opt-in and out of normal tests.

## Capabilities

### New Capabilities

- `adapter-cost-trial`: reproducible comparisons with independent acceptance checks and separate usage, cache and launch metrics.

### Modified Capabilities

None.

## Impact

Repository trial artifacts, team guidance and CLI examples. No runtime, schema, provider or access policy change.
