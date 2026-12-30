## ADDED Requirements

### Requirement: Inspect the assigned timeout ceiling

Human operator `task show ID --verbose` SHALL identify the task's pinned timeout cap in seconds, including the default, without presenting it as an actual or promised launch limit.

#### Scenario: Raise the default for a stopped queue

- **WHEN** an ordinary writer task is queued with timeout omitted and another for the same writer after raising the setting to 900 seconds
- **THEN** before startup the operator can identify the old ID's 300-second cap and the new ID's 900-second cap from verbose detail alone, including in piped and narrow output

#### Scenario: Raise an explicit limit

- **WHEN** the same stopped-queue comparison starts with an explicit 120-second limit and ends at 900 seconds
- **THEN** verbose detail identifies 120 and 900 seconds respectively even though the member now shows 900

#### Scenario: Lower the startup limit

- **WHEN** a task assigned at 900 seconds has an acknowledged launch under a 1-second startup setting
- **THEN** verbose detail still identifies a 900-second cap while the recorded attempt reports a 1-second limit

### Requirement: Preserve inspection boundaries

The new field SHALL be exclusive to verbose human task detail and inspection SHALL remain read-only.

#### Scenario: Inspect repeatedly or in other formats

- **WHEN** an operator repeats inspection and compares concise task detail, lists, JSON and verbose JSON
- **THEN** concise detail and lists have no added field, JSON retains explicit assignment values and omits unset timeouts in both modes, and inspection adds no jobs, generations, attempts, decisions or charges

#### Scenario: Pending approval

- **WHEN** a task has a pending approval showing the assignment cap
- **THEN** the verbose field agrees with that cap and inspection leaves the approval pending
