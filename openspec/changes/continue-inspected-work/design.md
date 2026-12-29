## Context

L13 r2 accepted the first product diff. The second cumulative candidate retained r2 but lost a path space in terminal wrapping. The t15 timeout had no receipt for the resulting code. A second work queue made observation dependent on a manual handoff.

## Goals / Non-Goals

Use a single control project and explicit task-scoped execution paths; distinguish verified effects from product approval. Support already provisioned local directories including disposable copies and worktrees. No provisioning, cross-project queue imports, permission escalation, remote deployment or automatic writer recovery.

## Decisions

- Keep `Project` and all operator commands at the company root. Store the canonical working directory and filesystem identity on the assignment rather than changing the supervisor's process directory. Copy this metadata to children, consultations and successors. Restrict explicit selection to operator intake, reject state overlap and changed targets, and keep tool-denied work in the restricted directory. Use the existing assignment in the session key; do not share persistent sessions across workspaces. Status identifies the selected project/home and active workers' workspaces. Use lossless terminal path rendering, not word wrapping.
- Pin the timeout at assignment and cap it by the supervisor's current definition. Missing means 300 seconds, positive values through 3600 are allowed. Keep stop, exit verification and series admission independent of worker timeout.
- Older readers ignore unknown assignment fields, so a shared version could dispatch a workspace task at the company root. Use a distinct user_version and an opt-in transactional upgrade under the supervisor lock. Validate the existing schema, ownership and assignments first. No table rewrite, downgrade, or implicit upgrade on read.
- Extend stopped `cycle resolve` with an alternative to a successful sibling. Require an inspected revision and reason for an acknowledged project leaf timeout. Reject stale, ambiguous, already resolved, linked, unowned and closed cases. Attribute the record to the operator; keep its revision and rationale with the record. A disposition settles only that failure and neither changes its state nor grants a new launch. Keep the existing stopped reconciliation step for uncertain ownership.

## Risks / Trade-offs

Project tools are trusted same-user processes. Path identity is not a content hash or sandbox. An operator must inspect actual effects and keep the target stable. Running the control CLI from an arbitrary workspace can select a different project; use the authenticated channel. Session and assignment compatibility require defaults to round-trip old pinned JSON. Test refusals, session separation, propagation, deadlines, ownership and stopped reads on real fixture state.
