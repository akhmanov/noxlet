## Context

Schema 6 publishes one local branch per task. The next task currently starts at operator HEAD. Only the operator can grant engineering access; plans cannot select commands, routes or permissions.

## Goals / Non-Goals

**Goals:** a durable graph, integrated results, bounded planning and assessment, independent QA and parallel isolated workers. **Non-goals:** remote delivery, arbitrary merges, live spending without consent, or a full project tracker.

## Decisions

- Schema 7 adds initiative metadata, task membership and earlier-only prerequisites. Validate and insert plans atomically. Use a single shared eligibility view for lead and FIFO. Serialize changes in one initiative; different initiatives may run concurrently. Pin the initial Git base and compare-and-swap `noxlet/iN` from the last recorded tip. Never silently rebase or overwrite another writer. Explicit retries use fresh attempts and worktrees. Reconcile stopped, ambiguous work only against the expected generation and verified publication or operator-confirmed abandonment.
- `goals add --workflow NAME` requests a plan in engineering lead mode. Reuse the lead slot, bounded context, no-tool policy and recovery. Supply the tracked file inventory and README excerpt at the pinned base. Require earlier-only dependency indices, task acceptance criteria, bounded plan size and explicit human answers for product questions. Request a final assessment of committed evidence; hold gaps for the operator.
- Initiative work adds a separate QA session before review, with the task criteria, actual diff and runtime results. QA can request correction and must supply independent acceptance evidence. Allow independent executable probes via a strictly typed local protocol rather than model-supplied shell commands. Recheck candidate identity before advancing. Preserve standalone workflows.
- Use one supervisor lock and durable claims, bounded concurrent workers in different isolated worktrees, and serialize planning. Operator environment variables pin per-role models and limits. Track run times and only reported token/cost fields. Default to one worker. Stop drains active children before unlocking.

## Risks / Trade-offs

Serial integration limits throughput within one initiative but avoids unverified merges. A stale base or ambiguous Git write requires reconciliation. Local checks and generated programs require a trusted project. Downgrade needs a backup before `init`.
