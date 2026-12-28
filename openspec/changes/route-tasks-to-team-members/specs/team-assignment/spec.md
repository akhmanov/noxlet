## ADDED Requirements

### Requirement: Inspectable team without an implicit leader
The CLI SHALL resolve inline and project Markdown members without requiring a role or coordinator. `team` and `team show <id>` SHALL expose resolved identity and execution settings offline, including in JSON.

#### Scenario: Minimal project
- **WHEN** a project defines only `team.author.instructions` and the operator lists the team without a worker installed
- **THEN** the roster contains only `author` and no process is launched

#### Scenario: Markdown with a project override
- **WHEN** `.noxlet/team/architect.md` references a profile and `team.architect` overrides its effort
- **THEN** inspection shows one member, the instruction source, the inherited adapter and model, and the overridden effort

#### Scenario: Invalid definitions
- **WHEN** a member references an unknown profile, a file outside the project or conflicting instruction files
- **THEN** validation identifies the invalid reference and no assignment is recorded

### Requirement: Deterministic direct assignment
For standalone tasks without a role or workflow selector, the CLI SHALL resolve exactly one member before queuing work, without model-based triage.

#### Scenario: Explicit recipient overrides default
- **WHEN** the default is `nox` and the operator submits `task --to developer "Inspect this change"`
- **THEN** only `developer` is assigned and the task receipt identifies that member

#### Scenario: Omitted recipient
- **WHEN** a task has no recipient and the project has a valid default or just one member
- **THEN** the default, or otherwise the sole member, receives the task without a coordination round

#### Scenario: Invalid or ambiguous recipient
- **WHEN** the explicit or configured recipient is unknown, or there is no default and the roster does not contain exactly one member
- **THEN** the CLI fails with a diagnostic identifying the selection problem, creates no task or task event and starts no worker

### Requirement: Bounded execution of the recorded assignment
The runtime SHALL preserve the selected member and requested settings across restarts, enforce current operator grants and report the effective execution route. A profile SHALL NOT confer authority.

#### Scenario: Direct work survives a restart
- **WHEN** the default changes after intake, supervision starts and the assigned member remains eligible
- **THEN** the original member receives the pinned instructions and requested settings, the report identifies the actual adapter, model and effort, and restarting after completion does not repeat the work

#### Scenario: Dispatch is no longer authorized or supported
- **WHEN** the member is removed, a required grant is revoked or the adapter cannot honor the requested effort
- **THEN** the failure is visible before a model call and no substitute member, route or permission is selected

#### Scenario: Interrupted process with unknown effects
- **WHEN** the supervisor loses ownership after recording launch intent and cannot confirm exit
- **THEN** dispatch remains blocked pending stopped reconciliation of that attempt and a retry is a separate action
