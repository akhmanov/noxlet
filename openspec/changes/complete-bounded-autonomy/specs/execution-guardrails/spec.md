## ADDED Requirements

### Requirement: Execution profiles and isolation
The runtime SHALL enforce operator restrictions independently of task text and allow explicit per-task worktree isolation.

#### Scenario: Denied operation
- **WHEN** execution is denied or a tool-restricted worker reports tool use
- **THEN** denied execution cannot start and a forbidden result cannot complete work

#### Scenario: Isolated checkout
- **WHEN** worktree mode is requested for a local Git project with human edits
- **THEN** execution uses a detached checkout of the committed revision and preserves the original checkout; unsafe reuse is refused

### Requirement: Durable backoff
The runtime SHALL honor provider retry delays for the selected route without switching models.

#### Scenario: Restart during cooldown
- **WHEN** a throttled provider gives a retry delay and the supervisor restarts
- **THEN** queued work waits until the deadline, then admission resumes without replaying the failed task
