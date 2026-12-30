## Context

`src/ui.rs` prints one inspection command per hold. Both inspection and qualifying resolution remove the exact hold (`src/recovery.rs`); only a resolution counts toward cycle settlement. L13 t15 demonstrates the stakes, not observed misuse.

## Goals / Non-Goals

Make the stopped decision legible on each human snapshot. Do not select an action, predict eligibility, identify a series or change policy.

## Decisions

Use the shared status/watch renderer and existing job, generation, path and error fields. Label the inspection's limited effect for every hold. Only a task ID with timeout merits a conditional pointer to accessible requirements. Verify the destination actually explains eligibility; syntax alone is insufficient. Leave reconciliation separate. There is no new query, write, permission or crash window.

## Risks / Trade-offs

A root timeout can look like a child timeout. Refer only to qualifying children, never recommend a settlement command. Check narrow output and multiple holds for misattribution. Prefer the existing guide alone if the pointer misleads or proves redundant. Revert the presentation change alone if needed; no state migration.
