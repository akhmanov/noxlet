## ADDED Requirements

### Requirement: Declared independent acceptance
Noxlet SHALL pin a validated workflow for a selected local task and enforce its role order in both FIFO and lead mode.

#### Scenario: Explicit selection
- **WHEN** an operator selects a missing workflow, unsupported steps or an excessive rework budget
- **THEN** the CLI refuses the operation without creating a task or event

#### Scenario: Independent acceptance
- **WHEN** analysis produces a draft and a fresh reviewer approves that draft
- **THEN** the task completes once with the draft as evidence and a visible review summary

#### Scenario: Invalid acceptance
- **WHEN** a verdict comes from the author session, the wrong role, or a stale revision
- **THEN** no completion is recorded for that result

### Requirement: Durable bounded rework
The runtime SHALL preserve step progress and feedback across pauses, human questions and restarts, subject to the selected rework limit and task attempt cap.

#### Scenario: Correct and review again
- **WHEN** the reviewer requests an allowed revision and the supervisor restarts
- **THEN** the analyst gets the prior draft and feedback and a new reviewer must approve the replacement

#### Scenario: Limit reached
- **WHEN** another correction would exceed the allowed budget
- **THEN** the task fails visibly without another dispatch or publication of provisional evidence
