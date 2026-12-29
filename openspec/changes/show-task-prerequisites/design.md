## Context

CTO owns L04-01 on isolated baseline `f8be899b893a408f2592e4ff79ea4286ad100e6f`. `store::enqueue` records direct edges transactionally; `blockers` deliberately excludes successes. `TaskAction::Show` serializes the task or renders `ui::task`. The missing detail is consistent with projection loss, not evidence that a draft was lost or never supplied.

## Goals / Non-Goals

**Goals:** Recover exact direct IDs without receipts from operator task detail in both formats, even with similar titles and separate roots.

**Non-Goals:** Changing execution, worker context, member visibility, reporting, storage, policy or proving which version was actually read.

## Decisions

Read `dependencies` for the selected operator task, in numeric prerequisite order, once for either format. Prefer a detail-only projection over extending every serialized task or disclosing other tasks' links to limited members. Use `prerequisites` for ID strings and `Prerequisites` for nonempty text. Preserve `blocked_by`, including its separate wait semantics. A handoff note can help but cannot reconstruct an omitted record. Neither a parent nor a launch sequence is a substitute.

## Risks / Trade-offs

- Confusing history with readiness → show separate fields and test partially satisfied dependencies. Reads add no write, crash window, migration or recovery action; declared edges are fixed at intake.
- Mistaking fixture lookup for human benefit → replay the two editorial cases, distinguish scripted verification from blind identification and matched note timing. Reconsider scope if lookup still fails or a simpler handoff reliably suffices.
