## ADDED Requirements

### Requirement: Existing configuration is sufficient
The CLI SHALL recognize a valid project before explicit initialization and preserve the existing configuration and state.

#### Scenario: Inspection before intake
- **WHEN** a caller inspects a nested configured project without a database
- **THEN** status is stopped with empty counts and no state files are created

#### Scenario: First use
- **WHEN** independent clients submit the first work or start supervision
- **THEN** they use one durable project queue without a separate init or schema reset and a following event consumer sees committed work

#### Scenario: Invalid state
- **WHEN** the marker is absent, configuration is invalid before first use or an incompatible database exists
- **THEN** the CLI refuses the operation with a specific error instead of replacing existing data or inventing a project

#### Scenario: Refused initial submission
- **WHEN** the first submission fails validation inside its transaction
- **THEN** the client publishes neither a database nor events for the refused work
