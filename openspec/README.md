# Noxlet change index

OpenSpec tracks work on Noxlet. `openspec list --json` counts checklist items; it does not decide which historical contracts still apply. Use [the current CLI](../docs/cli.md) and [architecture](../ARCHITECTURE.md) for implemented behavior. Keep the original evidence with its change, including unsuccessful trials.

## Current sequence

| Change | Scope |
| --- | --- |
| [dogfood-autonomous-team-development](changes/dogfood-autonomous-team-development/tasks.md) | Five-member trial and readable discussion history. |
| [enable-member-collaboration](changes/enable-member-collaboration/evidence.md) | Completed at `67d1735`: portable profiles, conversations, delegation, decisions and adapter qualification. |
| [route-tasks-to-team-members](changes/route-tasks-to-team-members/evidence.md) | Completed at `67d1735`: member identity, deterministic routing and pinned assignments. |

## Historical proposals

These record earlier iterations, not work to resume or contracts to copy wholesale into `specs/`:

- `establish-local-control-loop`, `complete-bounded-autonomy`: local execution, decisions and recovery evolved; the old backlog, mission and discovery commands were replaced.
- `enable-engineering-workflows`, `add-reviewed-workflows`, `track-review-findings`, `introduce-initiatives-and-task-dependencies`: repository-specific orchestration gave way to project skills and generic task dependencies. The [finance trial](changes/introduce-initiatives-and-task-dependencies/evidence.md#authorized-live-trial-personal-finance-tracker) exhausted its budget. Its open acceptance item is retired, not a pass.
- `add-bounded-ai-lead`, `configure-agent-workflows`, `configure-single-project`, `remove-legacy-runtime`, `simplify-operator-cli`: earlier configuration and leader-specific interfaces. Follow [the upgrade instructions](../docs/cli.md#local-control-loop) instead.

Archive accepted changes explicitly. Check for superseded requirements before syncing any historical delta.
