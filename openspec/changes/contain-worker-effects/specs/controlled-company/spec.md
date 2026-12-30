## ADDED Requirements

### Requirement: Bounded effects
The supervisor SHALL monitor an owned process group from launch and quarantine uncertain termination.

#### Scenario: Slow acknowledgement or redirected child
- **WHEN** a worker exceeds its effective deadline or leaves a process behind with closed pipes
- **THEN** delayed acknowledgement cannot turn timeout into success and no surviving owned writer is reported as cleanly stopped

### Requirement: Common admission
The company SHALL prevent autonomous repetition of a timed-out writer through tasks, messages or queued work in the affected location until explicit inspection.

#### Scenario: A second request is waiting
- **WHEN** a project writer times out before a second assignment or delivery starts
- **THEN** the affected work is held without another charge and independent work can proceed

#### Scenario: Replay
- **WHEN** a caller changes only the key after inspection
- **THEN** an identical autonomous write cannot be repeated and the original receipt remains available

### Requirement: Visible authority
Operators SHALL see the target of an approval, effective limits and launch scope. Task-scoped deliveries SHALL respect their series.

#### Scenario: Cancelled series
- **WHEN** a task belongs to a cancelled grant
- **THEN** addressed notes cannot start independent work and frozen work does not prompt startup

### Requirement: Company overview
The operator SHALL be able to watch recorded objectives, budgets, activity, decisions and blockers from the control project without launching workers.

#### Scenario: Offline observation
- **WHEN** a client watches a stopped project while another client submits work
- **THEN** it observes the updated queue without creating an assignment or holding a transaction between samples
