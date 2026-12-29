## Context

The operator can resolve using a later successful sibling. The manager can independently create a linked substitute. A stopped supervisor does not imply an empty queue.

## Goals / Non-Goals

Keep the current generation authoritative. Do not lose accepted work, silently cancel queued work or allow a stale launch. Do not attempt to judge semantic equivalence.

## Decisions

Reject a conflicting disposition in the same transaction before inserting a record. A linked check in progress or already successful takes precedence over an unrelated sibling. A failed or interrupted substitute still permits inspected operator fallback. Recheck the resolution ledger at dispatch for existing queues. Keep explicit operator retry distinct.

## Risks / Trade-offs

The operator may need to resume the existing check instead of recording an alternative. A legacy conflicting queue may require inspection after refusal. Test the normal linked path, an unlinked sibling, and restart across the conflicting state.
