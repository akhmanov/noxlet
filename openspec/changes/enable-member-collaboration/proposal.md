## Why

After [direct team assignment](../route-tasks-to-team-members/proposal.md), an operator still has to relay questions, results and feedback. A team should handle those exchanges itself, whether asked to decide independently or to consult the operator first.

## What Changes

- **BREAKING** Replace leader-specific coordination, goals, workflows and guidance with tasks, conversations, scoped delegation and revisable decisions. Move domain processes to member instructions and skills.
- Share operations across human, script, external agent and authenticated member callers, starting with the headless CLI. Preserve different authority for each caller.
- Reuse existing Agent Skills and member definitions across adapters. Qualify changes on Noxlet itself, beginning with an external coordinator.

## Capabilities

### New Capabilities

- `member-collaboration`: durable communication, bounded delegation and project decisions.
- `portable-team`: interoperable team configuration, skill discovery and adapter selection.

### Modified Capabilities

None archived. Builds on the separate `team-assignment` proposal.

## Impact

Follow-up backlog for the CLI, SQLite state, execution protocol, configuration, adapters and field trials. Deliver in verified slices. No bundled engineering process, skill package manager, interactive terminal or mandatory MCP server.
