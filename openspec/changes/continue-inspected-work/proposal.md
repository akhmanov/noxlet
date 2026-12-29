## Why

In L13 a developer timed out after 300 seconds, leaving a testable revision and a permanent settlement barrier. The operator also saw an empty queue because work had been started from an isolated checkout. Keep orchestration at the company root and make inspected outcomes explicit.

## What Changes

- Bring in the accepted L13 replacement detail and fix the blocked queue-selection display, including terminal wrapping.
- Pin an operator-selected `--workspace` on root tasks and cycles, inherited by their worker trees. Retain the original company queue and route, trust, and decision authority.
- Allow bounded `timeout_seconds` per member, 300 by default, 900 for the company developers.
- Let a stopped operator resolve an exact timed-out project child after inspection using a revision and reason. Preserve the failed run; never replay a writer or infer acceptance from its exit.
- **BREAKING** Gate new assignment semantics with schema 20. Offer an explicit stopped `init --upgrade` for intact schema 19 queues. An actual 0.2.0 read silently discarded the new workspace binding.

## Capabilities

### New Capabilities

- `inspected-work`: auditable local execution and recovery across separate working directories.

### Modified Capabilities

None archived.

## Impact

Operator CLI, worker execution and session identity, task and series inspection, assignment metadata, queue version, reports, team definitions, docs and isolated tests. No scan of other queues, implicit migration, automatic integration or publication.
