## Why

An operator or external agent should be able to run one team from a single YAML project without a registry, a second coordinator or software-specific setup.

## What Changes

- Add `noxlet.yaml` for one leader, reusable role settings, named agents and optional ordered workflows. Resolve defaults locally; keep legacy projects readable.
- Let the CLI inspect the team and assign an agent directly. Give the internal leader the declared roster for delegation and keep model and concurrency choices within operator limits.
- Support goal coordination from the same project with operator-controlled approval and durable progress. No multi-project services or live provider runs.

## Capabilities

### New Capabilities

- `single-project-team`: a declarative, self-contained project and event-driven coordination.

### Modified Capabilities

None archived.

## Impact

Discovery, CLI, project settings, worker handoff, supervisor, SQLite and operator docs. Use a YAML decoder, not a bespoke parser.
