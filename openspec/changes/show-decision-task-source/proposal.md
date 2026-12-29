## Why

In [three stopped cases](../../../.noxlet/backlog/find-assignment-from-choice.md), identical human decision lists point returning editors to different assignments. With only a remembered constraint, proving which active choice has a task takes up to four human reads; the JSON list already answers in one.

## What Changes

- Show each record's own task ID separately from authored text in unfiltered operator `decision list --verbose` only.
- Preserve supersession history and clarify that operators must inspect the task for its current state.

## Capabilities

### New Capabilities

- `decision-task-source`: Identify the assignment to inspect from a recorded choice in one verbose human list.

### Modified Capabilities

None.

## Impact

Operator list rendering, CLI regression coverage and reference. No new query, flag, dependency, storage or permission. Default and filtered lists, task and record detail, JSON, member behavior and the first cycle's discussion output stay stable.
