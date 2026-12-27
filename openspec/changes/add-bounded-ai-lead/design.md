## Context

The first loop serializes work through one OS lock and a SQLite claim before spawn. The lead must use that slot rather than introduce a second scheduler or accept arbitrary commands from a model.

## Goals / Non-Goals

**Goals:** prioritize a bounded window of ready local tasks by impact, confidence and effort; delegate to an analyst or reviewer; ask the human before ambiguous work; explain why the loop is idle. Preserve FIFO unless the operator sets `NOXLET_LEAD=1` for `run` or `start`.

**Non-Goals:** creating backlog items, repository changes, multiple providers, automatic consent, general workflow syntax and independent approval of delivery.

## Decisions

- Use one lead call per changed ready snapshot, not periodic model polling. Persist the input fingerprint and last relevant event sequence before spawn. Coalesce arrivals. Ignore lead bookkeeping and lifecycle notifications. Do not spend a call on an empty queue. Explicit resume can retry a failed or idle round.
- Use the same trusted route, bounded pipes, exit checks, deadlines and stop behavior. Run the lead with a tool-deny policy in a separate working directory. Send only IDs, titles and answers applicable to the current revision. Never interpret text as shell commands or model selection.
- Validate the result against the offered window at commit. A delegation records one pending role and revision, consumed by the ordinary claim transaction. An operator question consumes an attempt, uses the existing decision protocol and leaves other tasks eligible. Reject unknown roles, stale proposals, completion claims and self-approval. Two fixed analysis roles avoid a configurable permissions engine in this change.
- Add schema 3 via `init`, preserving existing data. Persist lead intent, PID, session and result separately from task runs. Lost ownership or an uncertain exit fences the workspace even when subsequently started in FIFO mode. Restore a pre-upgrade backup for downgrade.

## Risks / Trade-offs

An idle result may leave useful work queued. Expose the reason and allow explicit resume. Bounded snapshots may omit later tasks. This is a trusted host and an OpenCode policy, not an OS sandbox. A live provider trial requires separate operator consent.
