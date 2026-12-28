## Why

An external agent with only the executable can list commands, but needs repository documentation to configure a team, operate it safely and verify the outcome. The executable should teach its own operator contract in a new project.

## What Changes

- Embed an offline Markdown `guide` and distribute the optional host skill from `skills/noxlet/SKILL.md` through the external Skills CLI.
- Document a minimal host instruction, authority boundaries and a first assignment. Exercise them with a fresh operator and an isolated offline worker.
- **BREAKING** Reserve the bare word `guide` for a command. Use explicit `send` for that message.

## Capabilities

### New Capabilities

- `operator-onboarding`: learn the operator workflow offline before configuration and optionally install a reusable host skill.

### Modified Capabilities

None archived.

## Impact

CLI dispatch, embedded text, worker skill discovery, CLI tests and operator docs. No built-in installer, new runtime roles, global settings, schema or service.
