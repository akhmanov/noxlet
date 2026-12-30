## Context

The operator can inspect assigned settings while the queue is stopped. At claim, `src/jobs.rs` takes the smaller of the assignment limit and the member limit loaded at startup. Neither today's team file nor a previous attempt identifies the original cap reliably.

## Goals / Non-Goals

**Goals:** Make the assignment ceiling readable by ID alongside other pinned details before any launch, including in plain output.

**Non-Goals:** Predicting runtime, extending assignments, changing approvals, or adding a new query or machine field.

## Decisions

- Use the existing verbose task field renderer with `t.assignment.agent.timeout()`. This resolves an omitted value using the same default as execution. No new read, persisted value, grant or crash window is needed; interrupted inspection can be repeated.
- Label the value as a pinned cap with seconds. Direct operators to `team show MEMBER` for configuration and `report --task ID --json` for recorded launch limits. Computing a prospective minimum would imply knowledge of a future startup.
- Keep JSON as a fallback. Documentation alone would still require people to interpret an absent field while comparing tasks.

## Risks / Trade-offs

- A cap could be mistaken for an actual limit → check the 900-second pin against a 1-second acknowledged attempt and explain the minimum rule in both guides.
- Extra detail could obscure existing information → restrict it to verbose human detail and check narrow output, pending approvals and machine output. This does not establish fewer timeouts.
