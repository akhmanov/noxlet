## ADDED Requirements

### Requirement: Receive a correlated answer
The CLI SHALL wait up to five minutes by default on ask, support immediate receipts via --no-wait and send, and let an operator wait again by question ID.

#### Scenario: Offline question
- **WHEN** the supervisor is stopped
- **THEN** ask returns a queued receipt with human instructions to start, inspect and wait without resubmitting

#### Scenario: Independent questions
- **WHEN** two identical questions have distinct replies
- **THEN** wait returns only the selected question's reply even after shutdown

#### Scenario: Continue a conversation
- **WHEN** a single question receives a human-readable answer outside chat
- **THEN** the CLI shows a follow-up command preserving the actual discussion and recipient

#### Scenario: Interrupted processing
- **WHEN** a delivery fails, needs input or cannot progress
- **THEN** the CLI reports the state and a recovery step without retrying it

### Requirement: Guided local execution
The CLI SHALL diagnose prerequisites offline, guide setup and allow explicit persistent or one-start trust separately from project tool access.

#### Scenario: Clean project
- **WHEN** an operator runs doctor before setup
- **THEN** local blockers and unverified authentication are distinguishable without starting work or sending messages

#### Scenario: Revocation
- **WHEN** saved trust is revoked and no environment grant applies
- **THEN** a noninteractive start fails before probing any executable

#### Scenario: Noninteractive guidance
- **WHEN** setup has resolved the model but the project is not trusted and prompts are unavailable
- **THEN** the CLI directs the operator to explicit trust before start and distinguishes conditional login from mandatory steps

#### Scenario: One start
- **WHEN** the operator grants trust once in a terminal
- **THEN** only that launch receives permission and no project tool access is implied

### Requirement: Dedicated chat
The CLI SHALL address successive turns to one member on one new thread per chat.

#### Scenario: Follow-up
- **WHEN** a second question follows a reply
- **THEN** the first exchange is in the same conversation history and exit creates no delivery

### Requirement: Independent first-use audits
The repository team SHALL offer independently addressable UX discovery and clean project onboarding checks.

#### Scenario: Coordinator assignment
- **WHEN** the repository coordinator selects either specialist
- **THEN** its delegation policy permits the target and each can be assigned directly
