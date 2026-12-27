## Why

An analyst can currently close its own task. Operators need a way to require a second, independent assessment and a bounded correction before accepting analysis.

## What Changes

- Declare named analyst/reviewer workflows in `noxlet.toml` and select one with `backlog add --workflow NAME`. Preserve single-step tasks by default.
- Let the lead prioritize these tasks, then enforce review, optional rework and fresh review in the runtime. Expose progress, feedback and acceptance in the backlog and event stream.
- Limit scope to local analysis; no arbitrary commands, delivery approval or changes to the execution route.

## Capabilities

### New Capabilities

- `reviewed-workflows`: durable independent assessment and bounded revision of analyst results.

### Modified Capabilities

None. Earlier changes remain unarchived.

## Impact

Additive CLI, TOML and JSON contracts, schema migration, and separate model requests for review and rework on explicitly selected tasks.
