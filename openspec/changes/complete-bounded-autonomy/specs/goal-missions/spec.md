## ADDED Requirements

### Requirement: Bounded opt-in discovery
The supervisor SHALL use only explicit missions in lead mode, share the existing slot, respect a durable budget, and atomically admit at most one unique candidate with a pinned workflow per round.

#### Scenario: Discovery and idle
- **WHEN** a mission returns a reviewed candidate and later returns no work
- **THEN** its task and origin are visible and restart alone does not repeat the search

#### Scenario: Duplicate or cancelled proposal
- **WHEN** a candidate duplicates local work or its mission was disabled during discovery
- **THEN** no new task is created

### Requirement: Discussion is not consent
The CLI SHALL persist comments on pending decisions separately from operator answers.

#### Scenario: Human choice before review
- **WHEN** an operator discusses a candidate question while stopped and then answers it
- **THEN** discussion alone leaves it blocked, the explicit answer reaches the analyst, and review and bounded correction can complete before the loop goes idle
