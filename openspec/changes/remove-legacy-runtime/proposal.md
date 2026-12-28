## Why

Maintaining two project formats and a software-specific executor duplicates authority, state and tests. The operator wants one YAML team and delegates domain work to agents.

## What Changes

- **BREAKING** Remove TOML, Markdown role storage, preset installation, old workflows, missions, initiative commands, findings and Git/check execution. Keep YAML goals, dependencies, ordered handoffs, decisions and process recovery.
- **BREAKING** Use one current SQLite schema. Refuse incompatible local data; do not convert or erase it.

## Capabilities

### New Capabilities

- `yaml-only-runtime`: one project format and one role-neutral execution path.

### Modified Capabilities

None archived. This supersedes older development proposals where they conflict.

## Impact

CLI, storage, worker protocol, tests, examples and documentation. No migration tool or live model usage.
