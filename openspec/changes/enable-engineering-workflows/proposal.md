## Why

Slotcheck required the operator to copy source from a text result and run tests manually. A development task should deliver a local commit of exactly the changes checked by the runtime and accepted by a separate reviewer.

## What Changes

- Add an operator-enabled developer/reviewer workflow with pinned check commands and bounded rework in a dedicated Git worktree.
- Include new files in the actual review diff, send failed checks or reviewer feedback back to the developer, and publish local commit and check receipts through `report`.
- Keep discovery, ordinary analysis and existing permission profiles separate from write authorization. No remote operations, merge, or autonomous goal decomposition.

## Capabilities

### New Capabilities

- `engineering-workflows`: isolated development, verified review and local delivery.

### Modified Capabilities

None. Earlier capabilities are still unarchived.

## Impact

Extends TOML, CLI views, SQLite state and the OpenCode role protocol. Requires a trusted local Git repository with a base commit, developer access and operator-authorized checks. No hosted dependencies for testing.
