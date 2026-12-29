## ADDED Requirements

### Requirement: Historical task source in verbose decision inventory

The unfiltered human operator `decision list --verbose` SHALL identify each record's own non-null task ID separately from authored prose, preserving order, author, choice, reason and replacement history. It MUST NOT infer a task from another record, thread, delivery, position or text.

#### Scenario: Similar choices with different sources

- **WHEN** identical choices include task, discussion and project records alongside a delivery-only record
- **THEN** the operator can identify the task records and their exact task IDs from that list alone, with no task attributed to the other records

#### Scenario: A choice is replaced

- **WHEN** a record and its successor are listed together
- **THEN** each shows only its own task association, matching its individual detail, and the original still identifies its replacement

#### Scenario: The operator returns after rejection

- **WHEN** the operator repeats the read after a waiting task is rejected
- **THEN** the historical association remains and `task show` distinguishes the changed state without any launch or approval caused by inspection

### Requirement: Scoped presentation only

The new presentation SHALL leave all other operator views, machine contracts, member access and execution unchanged.

#### Scenario: Known IDs and machine readers

- **WHEN** an operator uses default list text, a task-filtered list, task or record detail, or JSON with or without verbosity
- **THEN** those outputs retain their existing content and format

#### Scenario: Repeated inspection while stopped

- **WHEN** the operator lists choices and inspects a discussion repeatedly with the supervisor stopped
- **THEN** task-scoped corrections retain their verbose discussion targets, ordinary posts gain none, and status, attempts, events and member visibility do not change
