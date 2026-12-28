## Context

The YAML team path still carries a second implementation for TOML, Git publication, review findings, worktrees, missions and historical schema upgrades. These are development-era contracts, not requirements of current users.

## Goals / Non-Goals

Keep one YAML leader, team, task queue and goal lifecycle. Preserve operator decisions, scoped sessions, event replay, resource limits and process fencing. Domain-specific activity belongs to the agents. No compatibility shims or automated reset.

## Decisions

- Store the current schema in one file. Initialize only a blank database. Reject other versions before writing. Retain the exclusive supervisor lock for initialization and stopped recovery.
- Store plans, snapshots, priorities and cycles directly on goals. Link tasks and coordinator rounds to goals. Queue named assignments and pass outputs to the next step without checking their subject matter.
- Limit worker results to output, question or failure. Keep the leader's plan, delegation, question, idle and assessment protocol. Retain explicit reconciliation of ambiguous processes by generation or round.

## Risks / Trade-offs

The operator must stop an older supervisor using its original binary and select fresh state. Do not copy or delete existing data. Replace tests of retired functionality with YAML boundary coverage; preserve historical trial records.
