## Context

The operator answer transaction checks both persisted series state and the deadline. The pending queue currently tests only the answer and supersession fields. A stopped supervisor cannot be relied on to persist expiry.

## Goals / Non-Goals

Make actionable queues consistent with grant lifetime without losing evidence, editing old reports, or hiding reconciliation and failure holds. This does not cancel waiting tasks or change grant semantics.

## Decisions

Use the existing task-to-series relation and clock predicate for live inspection and mutations. Derive `closed` only for otherwise pending questions. Preserve resolved and superseded history. Never use thread identity: unrelated work can share a discussion. Keep immutable reports as observations at their original timestamps. Avoid a migration or a periodic cleanup job.

## Risks / Trade-offs

The deadline can pass between inspection and submission; the write still checks the current grant. Test cancellation, stopped expiry, pause, unrelated approvals, history, and unchanged event cursors on read/refusal.
