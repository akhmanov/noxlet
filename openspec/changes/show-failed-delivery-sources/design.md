## Context

`supervisor::snapshot` counts jobs and reads issues in one transaction. The issues query uses `jobs.delivery` only to choose the `x` or `t` prefix and omits `jobs.thread`. The UI cannot recover these IDs from the recipient, error or job number. The queued inventory already uses both columns.

## Goals / Non-Goals

**Goals:** Identify the original message and discussion for each current failure without consulting history. Preserve ordering, counts, diagnostics and the operator-only verbose boundary.

**Non-Goals:** Changing recovery, determining whether effects occurred, recommending retries, exposing content or altering persisted or machine-readable data.

## Decisions

Use the existing issues query and human verbose gate. Carry `thread` and the non-null `delivery` message ID from the same failed job into its existing display row. Never derive them from attempts, reply IDs or matching text. A second read could race a requeue. The status reader remains read-only: no new authority, crash window or migration. A later transition is reflected on the next read.

CTO owns this local choice under CEO r1, with CPO t2 and COO t3 advice (m1–m4). The existing status-plus-log procedure works and a single log can be scanned manually. Prefer the narrow change because it removes the history match even after a requeue. Use the procedure if verification fails; reconsider if unaided operators do as well with the checklist.

## Risks / Trade-offs

- False links from overlapping ID spaces or stale failures → compare distinct job, message and thread IDs to independent discussion snapshots before and after requeue.
- Extra row width or unintended disclosure → add only two IDs; compare other views, empty cases and non-failed rows against the baseline. Withhold on regression. The local patch can be dropped without restoring state.
