## ADDED Requirements

### Requirement: Complete queued delivery inventory
Human operator `status --verbose` SHALL identify every currently queued message delivery exactly once in ascending numeric delivery ID order from the same snapshot as its count. Each pointer SHALL contain only delivery ID, thread ID, message ID and recorded recipient.

#### Scenario: Multiple discussions and fan-out
- **WHEN** messages in different discussions have queued deliveries, including one message addressed to two members, alongside queued tasks and nonqueued deliveries
- **THEN** the inventory matches the queued delivery count and includes both recipients as distinct deliveries with the same source message and discussion
- **AND** it excludes tasks, other delivery states, titles and message bodies

#### Scenario: Empty inventory
- **WHEN** no message delivery is queued
- **THEN** verbose status omits the inventory section

### Requirement: Read-only operator scope
The inventory SHALL leave project state and access unchanged and SHALL be absent from ordinary status, JSON and member responses.

#### Scenario: Repeat while stopped
- **WHEN** an operator repeats verbose status on a stopped project without intervening writes
- **THEN** the same pointers appear without starting supervision or changing jobs, attempts or events

#### Scenario: JSON precedence and other callers
- **WHEN** the operator reads plain status or requests JSON with or without verbose, or a member requests status
- **THEN** each receives its existing response without the inventory
