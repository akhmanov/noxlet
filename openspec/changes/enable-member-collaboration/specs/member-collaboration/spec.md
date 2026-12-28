## ADDED Requirements

### Requirement: Addressed conversation
The CLI SHALL support direct and group messages, questions, independent threads and task discussions without a mandatory leader.

#### Scenario: Explicit delivery
- **WHEN** a caller uses a message shorthand or addresses several members in a thread
- **THEN** the equivalent send is recorded once, only addressed or subscribed members wake, and no task or intent-classification call is created

#### Scenario: Independent context
- **WHEN** a member works in two threads and a session becomes unavailable
- **THEN** each discussion retains its own history and the member can resume from that discussion without borrowing another session

### Requirement: Bounded collaboration
Members SHALL be able to delegate, ask and wait within operator limits. A caller MUST NOT acquire operator rights through a message, skill or claimed identity.

#### Scenario: One slot
- **WHEN** a member waits for another member's answer or subtask with concurrency one and supervision restarts
- **THEN** the other member can run, the correlated result resumes the caller once and unrelated replies do not satisfy the wait

#### Scenario: Unauthorized or cyclic work
- **WHEN** a stale attempt requests work, delegation would close a wait cycle or a request exceeds the permitted recipients, depth or run budget
- **THEN** the request is visibly refused without dispatch or a stranded waiter

### Requirement: Revisable decisions and explicit consent
The system SHALL retain project decisions independently of task and member lifetimes and distinguish them from authorization.

#### Scenario: Independent decisions and later reconsideration
- **WHEN** a team asked to decide independently records a decision and later revises it
- **THEN** a JSON query by task exposes both decisions, their public rationale, authorship, source discussion and supersession link

#### Scenario: Required operator decision
- **WHEN** a separate action requires explicit operator approval and a member records agreement or the instruction changes
- **THEN** dispatch remains blocked until an authorized answer for the current revision is committed exactly once
