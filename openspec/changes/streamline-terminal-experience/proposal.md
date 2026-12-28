## Why

A checkout with a valid team still asks for `init`, and its roster loses alignment when member IDs, model IDs or paths differ in length. Operators need the next action and current work to stand out without interpreting internal JSON.

## What Changes

- **BREAKING** Treat a configured project with absent state as an empty stopped queue on inspection. Create durable state on first use; keep `init` as the explicit scaffold.
- Use compact tables for lists and richer sections for status, results, conversations and questions. Add global `--verbose` for operational detail, adaptive terminal styling and plain redirected output.
- Explain failures and possible next commands. Preserve JSON, streams, caller restrictions, recovery and existing state.
- Use the pinned Noxlet team on an isolated candidate to implement and check the first-use path.

## Capabilities

### New Capabilities

- `configured-first-use`: automatic queue availability without implicit project creation.
- `terminal-presentation`: one human presentation layer across existing commands.

### Modified Capabilities

None archived.

## Impact

Project discovery, SQLite opening, command dispatch, terminal output, tests, operator documentation and local candidate. No TUI, new service or migration.
