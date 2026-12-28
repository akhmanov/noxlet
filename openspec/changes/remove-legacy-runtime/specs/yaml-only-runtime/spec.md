## ADDED Requirements

### Requirement: Single execution contract
The CLI SHALL accept only YAML team configuration and reject obsolete commands, profiles and storage without overwriting local data.

#### Scenario: Superseded database
- **WHEN** initialization encounters a previous schema
- **THEN** it refuses to upgrade or reset the database and reports the required operator action

#### Scenario: Agent-managed work
- **WHEN** agents execute a planned task or ordered handoff
- **THEN** the runtime preserves task dependencies and recorded outputs without creating a checkout, evaluating product quality or publishing a commit

#### Scenario: Ambiguous ownership
- **WHEN** a process loses its owner
- **THEN** the operator must confirm termination for the matching generation or round before reuse
