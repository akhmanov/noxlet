## ADDED Requirements

### Requirement: Discover and assign work
The CLI SHALL expose project roles and workflows, safe role creation and editing, and simple task submission with optional pinned role or workflow.

#### Scenario: Role changes after assignment
- **WHEN** an operator edits the selected role after queueing a task
- **THEN** the queued worker receives the pinned instructions and later assignments use the edited instructions

#### Scenario: Unsafe or conflicting role
- **WHEN** a role creation collides with existing content or targets an unsafe path
- **THEN** no existing content is replaced

### Requirement: Operator preferences and visibility
Noxlet SHALL apply saved operator route and concurrency settings on startup while honoring explicit overrides and showing actual active work.

#### Scenario: Per-role override
- **WHEN** a running worker uses an explicit role model different from the saved model
- **THEN** its task and actual model are visible and the stored preference is unchanged

### Requirement: Durable operator guidance
Messages SHALL reach only the intended task revision or next lead round and SHALL NOT grant execution or resolve a question.

#### Scenario: Offline message
- **WHEN** an operator leaves guidance while a question is pending
- **THEN** the question remains pending and the next applicable claim after an answer includes the message
