## ADDED Requirements

### Requirement: Explain an inspection before releasing a hold
Human status and watch SHALL identify each held job, generation and workspace, require stopped supervision, verified termination and inspection of effects, and explain that the indicated `task inspect` releases only that hold without settling a cycle failure. Reading status SHALL preserve state and machine output contracts.

#### Scenario: Timed-out task
- **WHEN** a task timeout holds a workspace
- **THEN** the operator can locate inspected-revision requirements for qualifying cycle children without a claim of eligibility, invented cycle ID or settlement command
- **AND** no guidance implies permission to act with unresolved ownership, retry, approval or refund

#### Scenario: Other or absent holds
- **WHEN** a delivery or non-timeout hold appears, even alongside a task timeout
- **THEN** its guidance offers no inspected-revision path
- **AND** a snapshot without holds shows no hold advice

#### Scenario: Distinct stopped decisions
- **WHEN** an operator records inspection alone for a qualifying child
- **THEN** its hold clears but the cycle failure remains unresolved
- **AND** choosing inspected-revision settlement instead clears both barriers, preserving the failed generation and charge and permitting funded continuation without replay
