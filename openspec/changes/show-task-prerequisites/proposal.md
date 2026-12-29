## Why

In [L04-01](../../../.noxlet/backlog/identify-reviewed-draft.md), a returning editor could see two successful results but could no longer identify which draft the review depended on. Successful work disappears from current blockers, and run order cannot establish the link.

## What Changes

- Show all direct `--after` task IDs separately from unresolved blockers in operator `task show`, in text and JSON, including after completion and shutdown.
- Document the distinction and verify the link against similar drafts. An ID identifies the declared task, not a particular revision or proof of reading.

## Capabilities

### New Capabilities

- `task-prerequisite-visibility`: persistent visibility of declared links in operator task detail.

### Modified Capabilities

None.

## Impact

Additive operator output, focused CLI tests and `docs/cli.md`. Use existing dependency records. No new state, permissions, scheduling, worker input, report workflow or dependencies.
