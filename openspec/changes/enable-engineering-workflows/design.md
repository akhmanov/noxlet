## Context

Schema 5 supports reviewed analysis and clean detached worktrees. Developer output instead needs a persistent candidate tree, runtime checks, independent review of the diff and an identifiable local commit.

## Goals / Non-Goals

**Goals:** an explicit `backlog add --workflow` on a trusted Git project delivers a checked local branch through FIFO or lead triage. **Non-goals:** goal decomposition, autonomous mission writes, remote delivery, OS sandboxing or arbitrary shell scripts from model output.

## Decisions

- Require `NOXLET_PROFILE=engineering` in addition to the trusted project, model and executable. Pin a named developer/reviewer declaration with one or more explicit check commands. Reject mission selection and lead attempts to escalate ordinary tasks. Pass argv directly, with a bounded timeout and minimal environment.
- Reuse the task's detached worktree. Stage the complete candidate including new nonignored files and capture a Git tree ID. Refuse an empty, binary or oversized review diff. Require a clean match against the pinned tree between steps. Keep source and raw check output out of SQLite events. A separate tool-denied reviewer gets the actual diff, developer summary and check results.
- Check failure or requested revision returns to the developer within a shared correction budget of 0–3. Each correction reruns checks. Bind verdicts to a fresh session, unchanged task, generation, base and candidate tree. Questions use the existing offline path.
- Create the commit from the exact approved tree using Git plumbing and a create-only local branch. Record intent before publishing the ref and a receipt with completion. A lost acknowledgement leaves the task held for reconciliation, never speculative replay. No transaction spans a subprocess.
- Upgrade with `init` to schema 6, preserving existing workflows. Restore a backup for downgrade. Surface outcomes via `report` and the existing event stream.

## Risks / Trade-offs

Checks and developers run on a trusted host; a worktree is not a sandbox. Keep failure feedback to command identity and exit status; the developer can reproduce it locally. A complete bounded diff is preferable to approving a truncated one. The local branch is for human acceptance, not a merge.
