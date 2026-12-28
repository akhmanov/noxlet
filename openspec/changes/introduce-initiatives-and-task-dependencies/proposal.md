## Why

The Notes trial needed manual base selection, task decomposition and independent acceptance. Operators should be able to give one goal, inspect the resulting graph and receive one verified local branch.

## What Changes

- Add initiatives, dependencies, explicit retries and reconciliation, and conditional integration branch updates.
- Allow an explicitly authorized goal to request a bounded plan, product clarification and a final assessment. Require independent QA before code review for initiative tasks.
- Allow bounded concurrent execution across isolated initiatives, configurable model routing and per-role limits. Report observed usage without inventing costs.
- Demonstrate a personal finance project with fixture processes. Live model calls and remote delivery require separate authorization.

## Capabilities

### New Capabilities

- `initiative-delivery`: goal planning, dependency admission, independent acceptance, isolated concurrency and local delivery.

### Modified Capabilities

None. Earlier changes are unarchived.

## Impact

Additive CLI, SQLite migration, Git branch handling, worker protocols and operator settings. Existing standalone tasks retain their current defaults. Multi-repository delivery, CI, push and merge remain outside this iteration.
