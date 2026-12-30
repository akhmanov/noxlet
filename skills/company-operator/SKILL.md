---
name: company-operator
description: Use when authorized as the external operator for this repository's company rehearsal, live trial or recovery.
metadata:
  noxlet-role: operator
---
# Operate the Noxlet company

External host only. Workers stay in their assignment. Keep this guide outside worker skill paths. Read [authority](../../.noxlet/company/AUTONOMY.md) and [operating rules](../../.noxlet/company/OPERATIONS.md). A live trial requires explicit scope, project-tool grant, subscription route, deadline and total launch allowance. This guide grants none of them.

## Rehearse offline first

From the repository root with the [local toolchain](../../CONTRIBUTING.md#setup):

```sh
just --command cargo build --locked
python3 scripts/rehearse-company.py
```

The script pins the built CLI, copies only roster and skill inputs under `target/`, selects a scripted adapter, checks roles, refusals, handoffs, recovery and revisions, then stops and cleans up. Expected: 24 acknowledged fixture launches across seven active identities, two paired verification waits, one denied delegation and one stopped writer. This proves mechanics only.

## Control a trial

Use the pinned executable from the normal company root and the same approved queue for supervision and observation. Record `--version --verbose`, project, home and `--workspace` destination. With an approved grant, create one keyed `cycle create --workspace /absolute/candidate ...` and observe `status --watch`. Keep credentials outside both checkouts. Compare `report` and `outside_series` against the preflight baseline. No unrelated submissions. Task-addressed deliveries use the grant; ordinary thread deliveries do not. Stop on unknown effects. Verify group termination and changes before a stopped `task inspect` or `cycle resolve --inspected-revision`. Never infer approval from a successful exit.

1. Use the [mission](MISSION.md) and [isolation procedure](../../ROADMAP.md#first-team-trial). Keep a private ledger outside the candidate. Before each submission write `trial/project | phase and unique title | intent | base or diff ID | allowed files | deadline | allowance remaining`. After submission add task, thread, decision and result IDs. Supply sanitized snapshots; never choose the initiative or fix the candidate for the team.
2. Before admission inspect `status`, `task list`, `decision`, `report` and actual files. Reserve the full per-root maximum for each outstanding or new root, including consultations and resumptions. Charge completed roots by acknowledged launches and hold ambiguous starts unresolved. Start only a known queue within the total; no recurring tasks. Stop at the deadline, capacity refusal, throttle or ambiguous effects. No route substitution.
3. Missing receipt? Find a unique matching phase in the same project. Reuse its ID; inspect open questions and previous effects. If ambiguous, stop. A timeout can leave edits. Confirm exact generation and process exit while stopped before [reconciliation](../../docs/cli.md#retry-and-reconciliation). Never automatically retry. Keep completed work and original state intact.
4. Record each intervention: `phase | actor | planned infrastructure / Founder decision / rescue / independent check | cause | effect | receipt | remedy`. Mark any substantive rescue assisted. Relay reserved questions unchanged. Stop and verify zero workers, independently compare the diff to baseline and report results, failures, elapsed time, member routes, usage and gaps in the owning evidence. Never copy secrets or transcripts.

For series, monitor `cycle show ID --json`. `recovering` belongs to the funded parent; do not interrupt it. `operator_required` indicates an external decision or recovery boundary, not a command to kill a returning worker. Check `status` and `unsettled` first. Preserve uncertainty and stop new admissions at the external limits. Use stopped `cycle resolve` only after independently establishing an equivalent result and checking effects.
