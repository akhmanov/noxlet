## ADDED Requirements

### Requirement: Recorded job identity
Human cycle reports SHALL identify unsettled tasks and deliveries by recorded ID, generation and state without implying launch, retry, failure count or eligibility.

#### Scenario: Repeated observation and changed generation
- **WHEN** three stored failures have the same job and error at generations 1, 1 and 2
- **THEN** a reader can identify all three observations as two distinct failed generations in order, and see 1 and 2 after the first cursor
- **AND** sequence, time, error, effects, resolution links, JSON and empty replay are preserved without new work, events or charges

#### Scenario: Neighboring states
- **WHEN** task and delivery rows include zero, absent or null generation, a requeued positive generation or resumed work
- **THEN** zero denotes unclaimed, absent or null is unknown and recorded positive generations remain attached to their own job and state

### Requirement: Historical context
Stored reports SHALL distinguish historical facts from current guidance and direct readers to the matching current cycle before intervention.

#### Scenario: Recovery since settled
- **WHEN** a managed recovery report is replayed after replacement and settlement
- **THEN** the reader can identify the recorded manager and subsequent resolution without instructions to continue supervision or retry
- **AND** current show and list retain applicable live guidance

#### Scenario: Historical attention
- **WHEN** stored reports contain operator attention, pending decisions, overdue or draining indicators
- **THEN** the indicators and decision IDs describe that snapshot without prompting action on its old state
