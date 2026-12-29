## Context

L12 preserved t4 as failed while CTO accepted t5 in r1. The source of truth is the committed `cycle.resolved` event for the exact failed generation, including acceptance outside a series.

## Goals / Non-Goals

Expose acceptance without another lookup. A resolution does not change run state, satisfy a prerequisite or imply product approval. Do not infer the responsible operator from unresolved counts: a manager might still be working.

## Decisions

- Keep `failed` counts and show `resolved_failures` as a subset, separate from the state histogram. Subtracting from `failed` would break accounting; introducing a new state would change scheduling semantics.
- Read accepted events once per inventory in the same snapshot as tasks. Attach `replacement` and `resolution` only to matching failed rows. A proposed link or a successful sibling alone is insufficient. Prefer this over issuing `task show` per task or adding a persisted flag.
- Member status keeps its current root scope. Only the direct parent or a project inspector sees task-list pointers; seeing a prerequisite alone does not grant sibling visibility.

## Risks / Trade-offs

Keep identifiers visible even for long titles. Tests cover a successful but unaccepted substitute, stopped acceptance, member visibility and mixed outcomes. No extra storage migration.
