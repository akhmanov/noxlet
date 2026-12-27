## ADDED Requirements

### Requirement: Operator-selected bounded triage
The runtime SHALL admit a lead only on explicit operator opt-in, sharing the project slot and route limits. It SHALL expose the lead state, selected role and rationale.

#### Scenario: Prioritized assignment
- **WHEN** a lead assigns the second of two eligible tasks to the reviewer
- **THEN** the reviewer receives only that task first, and a committed event identifies the selection and reason

#### Scenario: Idle across restart
- **WHEN** the lead returns idle and the supervisor restarts without a meaningful change
- **THEN** no further model request occurs until eligible work changes or the operator explicitly resumes

#### Scenario: Ordinary queue
- **WHEN** a checkout asks for autonomy but the operator has not enabled the lead
- **THEN** local tasks run in queue order without a lead call

### Requirement: Constrained authority and recovery
The lead SHALL only delegate a current offered task to an allowed role, request human guidance for one or return idle. The runtime SHALL reject stale or unauthorized output and preserve ambiguous attempts for reconciliation.

#### Scenario: Ask before dispatch
- **WHEN** the lead identifies a product choice
- **THEN** the selected task waits for an operator answer, independent work continues, and the next triage includes the applicable answer

#### Scenario: Refuse unsafe output
- **WHEN** a lead tries to select an unknown role, target an unoffered task, grant approval, or act on changed inputs
- **THEN** its proposal cannot dispatch a worker or close a task and the refusal is observable

#### Scenario: Interrupted lead
- **WHEN** the supervisor disappears while the lead is executing
- **THEN** a restart holds the workspace and does not issue duplicate calls or dispatch a worker
