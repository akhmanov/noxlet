## ADDED Requirements

### Requirement: Linked replacement precedence
The runtime SHALL prevent conflicting operator settlement and subsequent autonomous execution for the same failed child generation.

#### Scenario: Another sibling succeeded
- **WHEN** a linked substitute is outstanding or successful and an operator selects a different completed sibling
- **THEN** settlement fails without a decision, event or change in queue state

#### Scenario: Settlement predates restart
- **WHEN** a persisted autonomous replacement is queued for a generation that already has an acceptance record
- **THEN** the supervisor refuses the stale claim before launching a worker or charging a generation
