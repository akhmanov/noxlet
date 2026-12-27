## Context

Schema 4 supports single-slot dispatch, durable lead snapshots and pinned analyst/reviewer workflows. The MVP must now find work from a goal without creating a self-waking model loop.

## Goals / Non-Goals

**Goals:** complete the milestone-two acceptance walkthrough on a trusted host. Preserve offline operations and default FIFO. **Non-goals:** unattended repository edits, provider switching, external delivery and arbitrary schedules.

## Decisions

- Store goals and explicit missions in schema 5 via `init`. Pin the selected workflow and a lifetime discovery budget. Reuse the lead's fenced round and no-tool route when the ready queue empties. Wake on registration, completion or explicit operator request, never bookkeeping or restart. One candidate per round; normalize titles and recheck all local tasks under the same write transaction. Empty and duplicate results consume budget and wait. Cancellation invalidates an in-flight proposal.
- A candidate can carry a pre-dispatch human question. Record it as generation zero before the four specialist attempts. Discussion is an append-only operator thread, visible on inspection, not consent. Only explicit resolution requeues work.
- Allow the operator to restrict execution to no tools or deny provider execution outright. Discovery and its tasks always use the tool-deny area. An optional detached worktree for ordinary tasks pins a local commit and refuses dirty or mismatched reuse. Never remove human work. An ambiguous spawn remains fenced.
- Store provider retry deadlines per route. Respect an explicit retry delay across restart, including manual resume; restore only queued work after the deadline. Unknown reset stays blocked until explicit resume. No speculative model probes or automatic retry of failed tasks.

## Risks / Trade-offs

Deduplication is lexical, not semantic. Discovery sees goal and backlog context, not arbitrary local files. Operator discussion does not invoke a model. OpenCode policies require a trusted installation, not an OS sandbox. Worktrees are retained for inspection. Downgrade requires a pre-upgrade backup.
