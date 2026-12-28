## Why

An operator should be able to give work to a named teammate without defining a role, configuring a leader or paying for a routing call. Noxlet's own team needs to test this path before relying on autonomous delegation.

## What Changes

- **BREAKING** Replace the `agents` roster and `task --agent` with `team`, `team show <id>` and `task --to <id>`. Resolve a missing recipient locally. Remove automatic triage for standalone tasks.
- Allow inline members and project Markdown definitions, with reusable execution profiles for adapter, model and optional effort. Show the effective settings before dispatch. Start with OpenCode.
- Keep direct work independent of goal planning. Retire the separate goal and workflow surfaces in a subsequent change, not as prerequisites for the first assignment.
- Verify a Noxlet team assignment with isolated fixture workers. A live trial needs separate authorization.

## Capabilities

### New Capabilities

- `team-assignment`: discover and inspect members, select one recipient and run a pinned assignment without a coordinator round.

### Modified Capabilities

None archived. This replaces the earlier unarchived proposals' standalone routing rules when implemented.

## Impact

Project configuration, starter example, CLI and JSON results, queue snapshots, session identity, OpenCode launch, operator guidance and acceptance tests. No second adapter, skill installer, messaging protocol or automatic database conversion.
