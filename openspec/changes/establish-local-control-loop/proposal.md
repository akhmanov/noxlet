## Why

An operator needs to queue a small piece of work, let an agent ask a question, disconnect and return to an unambiguous result. Prove that loop locally before automating which work to pick.

## What Changes

- Start from a buildable CLI and a reproducible development workflow.
- Initialize a project, queue a task, inspect workers and run one bounded local supervisor in either foreground or background.
- Support one OpenCode worker type, durable questions, offline answers and resumable event streams. Prove recovery using deterministic fixtures.
- Start with trusted local projects and analysis tasks. Autonomous planning, code delivery, cross-project coordination and remote task sources are later changes.

## Capabilities

### New Capabilities

- `local-project`: initialization, local backlog and CLI reporting.
- `worker-lifecycle`: supervision, adapter behavior and reconciliation.
- `decision-stream`: durable questions, human answers and event replay.

## Impact

New CLI, local TOML and SQLite formats, and a subprocess boundary. No network service, remote writes or automatic model calls on project discovery. No external API or database migration from another product.
