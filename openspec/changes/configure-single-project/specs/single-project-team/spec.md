## ADDED Requirements

### Requirement: Declarative project
Noxlet SHALL resolve one internal leader and a named team from YAML, preserving independent identities for members with a shared role.

#### Scenario: Role inheritance
- **WHEN** two members of a role receive tasks
- **THEN** each uses its own instructions and history with the configured model and operator limits

#### Scenario: Invalid reference
- **WHEN** a team member references an unknown role
- **THEN** initialization fails before creating a queue

### Requirement: Project coordination
Noxlet SHALL let the operator delegate a goal to one event-driven coordinator and inspect progress without a registry.

#### Scenario: Supervised plan
- **WHEN** a coordinator proposes work in supervised mode
- **THEN** work waits for operator acceptance and completion is presented for a separate decision

#### Scenario: Explicit assignment
- **WHEN** the operator assigns a named agent directly
- **THEN** the coordinator cannot substitute a different member and the result identifies the assigned agent
