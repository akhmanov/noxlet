## ADDED Requirements

### Requirement: Explicit isolated engineering
Noxlet SHALL require operator authorization and a pinned developer/reviewer workflow with mandatory checks before admitting local engineering work.

#### Scenario: No implicit write grant
- **WHEN** a checkout declares development checks but the operator has not selected engineering mode
- **THEN** no developer or check can run and the task cannot be completed as analysis

#### Scenario: Isolated implementation
- **WHEN** a developer creates source and tests in a dedicated checkout
- **THEN** checks run there and the reviewer receives the actual changes including new files, leaving the operator checkout untouched

### Requirement: Verified local delivery
The runtime SHALL require successful checks and a fresh independent approval on the same candidate before creating a local delivery branch and recording completion.

#### Scenario: Bounded correction
- **WHEN** a check fails or review requests a change
- **THEN** the developer receives feedback within budget, checks repeat, and exhausted work fails without a delivery branch

#### Scenario: Stale or ambiguous work
- **WHEN** the candidate changes after verification or the supervisor loses ownership during delivery
- **THEN** no stale approval can complete the task and ambiguous effects are held for reconciliation

#### Scenario: Local report
- **WHEN** the operator inspects an approved task after restart
- **THEN** the report identifies its base, worktree, check results, verdict and local commit without duplicate delivery
