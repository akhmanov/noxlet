## ADDED Requirements

### Requirement: Trace a discussion in the terminal
The human-readable `thread show` snapshot SHALL identify recipients of delivered or queued messages and the source of each reply, using only committed state.

#### Scenario: Multiple messages and replies
- **WHEN** the same member answers multiple questions and a group post has multiple recipients
- **THEN** each answer identifies the original message and the group post identifies its recorded recipients even after completion and restart

#### Scenario: Context and failure
- **WHEN** a thread contains an unaddressed context post and a failed delivery
- **THEN** the context post does not imply a recipient and the failed delivery remains visible with its ID and error

#### Scenario: Machine clients
- **WHEN** an operator requests `thread show --json`
- **THEN** the existing messages, reply links and delivery fields are returned without terminal annotations
