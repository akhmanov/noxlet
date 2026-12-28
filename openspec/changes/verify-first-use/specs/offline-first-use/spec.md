## ADDED Requirements

### Requirement: Try a queue without a global install
The README SHALL let an operator with the documented build prerequisites initialize an independent starter project, inspect its team and locate a queued task without starting a worker.

#### Scenario: First use from a checkout
- **WHEN** the operator follows the offline steps with no `noxlet` on PATH and no provider settings
- **THEN** the example resolves the built binary, shows `author` and `editor`, and lists the same task as queued for `author` with no running workers

#### Scenario: Separation from the checkout
- **WHEN** the checkout already has its own team
- **THEN** the example neither modifies that team's configuration nor queues work in the checkout
