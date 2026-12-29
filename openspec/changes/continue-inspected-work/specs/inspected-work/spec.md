## ADDED Requirements

### Requirement: Explicit stopped queue upgrade
The runtime SHALL prevent older supervisors from interpreting workspace assignments as company-root work. Only an explicit operator upgrade of a stopped intact version 19 queue SHALL retain existing assignments under version 20.

#### Scenario: Preserve the original queue
- **WHEN** an operator upgrades stopped version 19 state
- **THEN** the new reader sees the original jobs and history without a launch and older binaries reject the new version

#### Scenario: Refuse unsafe upgrade
- **WHEN** the queue is active, incomplete or has unresolved process ownership
- **THEN** the version and queue contents remain unchanged

### Requirement: Company-owned workspace execution
The operator SHALL be able to select a working directory independently of the company queue. The runtime SHALL pin it for the task tree and successor cycles, preserve the original project for inspection, and refuse a missing or substituted workspace rather than falling back.

#### Scenario: Work in an isolated copy
- **WHEN** a project worker delegates or advances a cycle in a selected workspace
- **THEN** trusted project work runs there, the company sees the tasks, progress and records, and text-only workers remain restricted

#### Scenario: Invalid destination
- **WHEN** a caller is a member or the selected directory disappears or changes identity
- **THEN** the caller cannot redirect execution and no command runs against the wrong checkout

### Requirement: Bounded member lifetime
Each attempt SHALL respect the smaller of the pinned and current member time limits, defaulting to five minutes.

#### Scenario: Slow worker
- **WHEN** an attempt exceeds its effective timeout
- **THEN** normal termination and uncertainty handling apply and a project writer is not retried automatically

### Requirement: Settlement by inspection
Only a stopped operator SHALL be able to record inspected effects for an exact timed-out project child with a revision and reason, preserving failure history and charges.

#### Scenario: Inspected work
- **WHEN** the operator resolves a verified current timeout on a stopped eligible grant
- **THEN** the decision is traceable, the same writer is not requeued, and any already funded continuation may proceed after all other barriers clear

#### Scenario: Unknown effects or stale input
- **WHEN** the supplied generation is stale, ownership is unresolved or the failed child is ineligible
- **THEN** neither a decision nor a settlement is committed

### Requirement: Unambiguous local inspection
Human status SHALL distinguish different selected paths even at a terminal wrap boundary. Task detail SHALL distinguish a completed substitute from an accepted one.

#### Scenario: Similar paths
- **WHEN** two homes differ only by a space at the wrap boundary
- **THEN** terminal and pipe output distinguish them before the first-task hint without creating state
