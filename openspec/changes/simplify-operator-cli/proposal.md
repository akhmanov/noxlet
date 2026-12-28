## Why

Operators should be able to discover a team, assign work and follow up from the terminal without reading source files or writing a workflow for every one-off task.

## What Changes

- List and inspect roles and workflows, create and edit local role instructions, and queue work directly by role.
- Store model and concurrency preferences in operator state, with explicit environment overrides. Show current task and model alongside worker identity.
- Allow durable, scoped guidance for a task or coordinator at the next dispatch. Guidance cannot resolve a decision, start a session, or grant access.

## Capabilities

### New Capabilities

- `operator-cli`: day-to-day team discovery, assignment, preferences, visibility and communication.

### Modified Capabilities

None archived.

## Impact

Additive CLI and JSON commands, local role files, private operator settings and messages, supervisor startup and worker context. No provider calls, interactive terminal dependency, or remote control channel required.
