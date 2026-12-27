## Context

Each task currently closes after one successful worker result. The lead can select a reviewer, but this alone cannot enforce independent acceptance.

## Goals / Non-Goals

**Goals:** pin an operator-selected workflow at enqueue, persist draft and review feedback, require independent approval, and bound repeat work. Preserve FIFO and optional lead triage for ordinary tasks.

**Non-Goals:** an arbitrary workflow language, cross-provider independence, new permissions, or automatic delivery.

## Decisions

- Support `[workflows.NAME]` with `steps = ["analyst", "reviewer"]` and `max_rework = 0` or `1`. Validate the selected declaration; snapshot it on the task instead of rereading mutable configuration between runs. Existing tasks have no workflow after `init` migrates to schema 4.
- The lead can prioritize the initial task or ask a question. A workflow starts with the analyst. Runtime-owned continuations bypass triage, share the same admission checks and use separate fresh processes. No additional scheduler. Keep the four-attempt ceiling including questions.
- Store the draft, author session, generation, instruction revision and feedback. The reviewer must return an explicit verdict in a different session for the current draft. An analyst cannot issue a verdict. Rework sends feedback and the prior result back for revision. Only approval publishes the analyst's result as final evidence.
- Commit step progress, run outcome and events together. Reject stale or mismatched proposals. Preserve questions at the current step, invalidate obsolete drafts on changed instructions, and use existing reconciliation for ambiguous launches. Restore a backup for downgrade.

## Risks / Trade-offs

Separate sessions on one route do not guarantee distinct models or unbiased judgments. A question may exhaust the remaining run budget. Report failures rather than accepting an unreviewed result.
