## ADDED Requirements

### Requirement: Discover routing before execution
The human CLI SHALL explain ordinary task and discussion operations and identify the effective unaddressed recipient or the need for explicit selection without dispatching a worker.

#### Scenario: Inspect a custom team
- **WHEN** an operator inspects an uninitialized project with a default or sole member
- **THEN** the roster indicates the same recipient that a plain task would select, and inspection creates no project state

#### Scenario: Ambiguous routing
- **WHEN** multiple members have no default
- **THEN** the roster explains how to select a recipient, and an unaddressed task is refused without intake

### Requirement: Verify source installation
The evaluation SHALL record whether an isolated Linux source install can operate a user-defined team outside the checkout.

#### Scenario: Offline answer and restart
- **WHEN** a local worker asks for input and supervision stops
- **THEN** the installed CLI can commit an offline answer, restart, return the result and stop without duplicating completed work
