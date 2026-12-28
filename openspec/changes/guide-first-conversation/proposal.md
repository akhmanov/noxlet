## Why

In a clean starter project `ask` returned IDs but no reply or next step. `start` then required shell configuration and `doctor` silently queued a message. A new operator should be able to reach a first answer from the terminal alone.

## What Changes

- **BREAKING**: wait by default on `ask`, with `--no-wait` for immediate receipts. Keep `send` asynchronous. Add `wait` and single-member `chat`.
- Reserve `doctor`, `setup`, `trust` and `untrust` for operator use. Offer explicit, scoped consent during interactive startup. Keep environment overrides for automation.
- Give the repository team separate UX discovery and clean onboarding verification roles.

## Capabilities

### New Capabilities
- `first-conversation`: guided local setup, correlated replies and repeatable first-use audits.

### Modified Capabilities

None archived.

## Impact

Operator CLI, user-local execution preferences, adapter discovery, repository roster, examples and isolated CLI tests. No new transport, provider or queue schema.
