## ADDED Requirements

### Requirement: Operator task detail preserves direct prerequisites

Operator `task show ID` SHALL identify all and only direct declared `--after` task IDs in a separate `Prerequisites` field when present and in a JSON `prerequisites` array of ID strings, ordered by numeric ID. `blocked_by` SHALL retain its current unresolved-only semantics. Inspection SHALL NOT schedule work, change decisions or expand access.

#### Scenario: Only some prerequisites have succeeded

- **WHEN** a task declares `--after t2,t1`, only t1 has succeeded and no other wait exists
- **THEN** text and JSON show prerequisites t1 and t2 and only t2 as a blocker

#### Scenario: Completed review among similar drafts

- **WHEN** two drafts t1 and t2 and review t3 declared only after t2 have succeeded
- **THEN** operator detail for t3 identifies only t2 in both formats, shows no active blocker and returns `blocked_by: []` in JSON
- **AND** repeated reads after stopping supervision preserve the link, result and attempt count

#### Scenario: No declared prerequisites

- **WHEN** a task has no direct `--after` links
- **THEN** JSON reports `prerequisites: []` and text names no prerequisites, regardless of parents, waits, threads or earlier tasks
