## ADDED Requirements

### Requirement: Durable dependency-aware local integration
The runtime SHALL admit only ready initiative tasks, pin each base to the prior accepted tip and conditionally advance one local integration branch.

#### Scenario: Dependent delivery
- **WHEN** a prerequisite commits before restart
- **THEN** its dependent sees the commit without an operator checkout and the report identifies both deliveries on the same branch

#### Scenario: Invalid dependency or stale branch
- **WHEN** a dependency is missing, forward or cross-initiative, or another writer has moved the branch
- **THEN** invalid graphs are refused atomically and external changes cannot be overwritten

#### Scenario: Retry and reconciliation
- **WHEN** the operator retries a failed task or resolves ambiguous work while stopped
- **THEN** attempts stay in history and a published commit is never replayed as a new task

### Requirement: Bounded goal to acceptance
An explicit goal workflow SHALL authorize a bounded plan, product decisions, QA before review and an evidence-based final assessment.

#### Scenario: One goal
- **WHEN** a goal is planned with multiple dependent tasks and a product choice
- **THEN** the answer reaches the affected work and the final report exposes integrated results and the assessment

#### Scenario: Independent defect
- **WHEN** QA detects a defect missed by developer checks
- **THEN** correction and repeated checks precede any approval and QA cannot approve its own changes

### Requirement: Limited concurrent work
The supervisor SHALL enforce operator-selected global and role limits and report actual routes and observed usage.

#### Scenario: Independent initiatives
- **WHEN** independent work is available with two slots
- **THEN** separate worktrees can run together, same-initiative work remains serialized and pause or stop prevents further admission
