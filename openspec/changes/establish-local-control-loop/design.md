## Context

We need a useful terminal loop before adding autonomous prioritization. The CLI must survive an absent supervisor and cannot depend on a hosted board. See [architecture](../../../ARCHITECTURE.md) and [CLI conventions](../../../docs/cli.md).

## Goals / Non-Goals

**Goal:** two independent local analysis tasks, a worker question, offline resolution and safe restart on one trusted host. A deterministic test worker exercises the same lifecycle as OpenCode.

**Non-goals:** AI planning, general workflow syntax, external write-back, untrusted execution, remote delivery, interactive discussion, quotas inferred from token counts and cross-project fairness.

## Decisions

1. Ship a small clap entrypoint first. Add serde, TOML and rusqlite at the project boundary; Tokio and tracing with supervision. Keep Cargo.lock under version control. The local project stores versioned inputs apart from operational state. A read command never initializes or starts a project.
2. The built-in source initially accepts a task title as its instruction. Use project-local stable IDs. Derive ready work from queued tasks with no blockers. Hold source revision and attempt identity in the claim. Local states: queued, running, waiting, done, failed, interrupted and needs_reconciliation. A pending question ends the worker run. Its answer requeues only work with no remaining block, preserving prior attempts.
3. Use a single lock holder per project. `run` and `start` enter the same reconciliation and admission loop. Commands write state and events in one transaction. Notifications are hints; a bounded DB read loop works while stopped. Persist the consumer's replay position outside the supervisor (pass `--after`). Do not prune first-generation history.
4. Require an explicit trusted execution choice and configured model before invoking a provider. Initially use one worker slot and bounded attempts. The worker emits one terminal result: completed with evidence, needs input with a question, or failure. Parse the adapter's JSON event stream separately from the worker payload; validate both and verify process exit before accepting a result. A new run can use the accepted answer and prior summary without a resumable session.
5. Commit launch intent before spawn. If exit or effects are ambiguous, fence that attempt and surface `needs_reconciliation`; never issue a speculative duplicate. Stop admission on explicit provider exhaustion. No automatic retry to another provider. Use isolated temporary state for all default checks.

## Risks / Trade-offs

- Separate invocations can race. Use conditional transitions and project-local event sequences. A losing writer has a stable error and no second event.
- CLI versions vary. Capture executable/version and test representative streams; report unsupported capabilities. A process exit of zero is not task completion by itself.
- Same-user local control is a trust boundary, not a sandbox. Keep authorization-sensitive external actions out of this slice. Do not equate one process's opinion with human approval.

## Acceptance walkthrough

In a temporary directory, initialize and enqueue A and B. Subscribe from sequence zero. A asks a question and releases capacity; B completes. Stop, race two answers to A, resume from the last processed sequence and start again. Verify one answer, a new attempt of A, one completion of B and a clean stop. Repeat with a crash after spawn and confirm ambiguous work is held. An opt-in real OpenCode run qualifies the adapter separately.
