## ADDED Requirements

### Requirement: Bounded complete frame reception
The supervisor SHALL accept an authenticated command received in fragments within its read deadline, without processing a disconnected or incomplete command.

#### Scenario: Split command
- **WHEN** a current member sends the prefix and remaining command separately within the read window
- **THEN** the command is processed once under the same ownership checks as a single write

#### Scenario: Stalled sender
- **WHEN** the command remains incomplete past the bound
- **THEN** no mutation occurs and the next valid connection can still be served
