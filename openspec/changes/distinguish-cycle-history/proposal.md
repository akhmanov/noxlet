## Why

A returning reader of `cycle report` can mistake repeated snapshots for different failures or follow recovery advice that has since expired. [L14 r5](../../../.noxlet/backlog/read-cycle-history.md) selects the human decision at replay; JSON already serves scripted readers.

## What Changes

- Identify each unsettled job, recorded generation and state without interpreting attempts.
- Present stored recovery and attention facts as history and refer the reader to current `cycle show` before acting. Keep live guidance actionable.

## Capabilities

### New Capabilities

- `cycle-history`: Human interpretation of stored bounded-cycle reports.

### Modified Capabilities

None.

## Impact

Local R1 in `src/ui.rs`, existing tests and `docs/cli.md` only. No change to queries, recording, JSON, cursors, policy, permissions or dependencies.
