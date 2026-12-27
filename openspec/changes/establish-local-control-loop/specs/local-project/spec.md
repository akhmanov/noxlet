## ADDED Requirements

### Requirement: Discoverable local CLI
Noxlet SHALL expose help and version without a project, provider or running supervisor. Operational commands SHALL separate machine output and diagnostics.

#### Scenario: Discover the binary
- **WHEN** an operator requests `--help` or `--version` in an empty directory
- **THEN** the CLI prints the requested information and exits successfully without creating project files

#### Scenario: Machine-readable failure
- **WHEN** an operational command with `--json` fails because no project is selected
- **THEN** it exits 1 with a structured error on stderr and no success value on stdout

### Requirement: Project and built-in backlog
Noxlet SHALL support initialization and persistent local tasks independently of Git, a hosted service and an active supervisor.

#### Scenario: Safe initialization
- **WHEN** an operator runs `init` twice in the same root after editing its configuration
- **THEN** the second invocation preserves those edits and the original project identity

#### Scenario: Offline task entry
- **WHEN** an operator runs `backlog add` from a subdirectory while stopped
- **THEN** the task is visible with the same ID in `backlog` at the root and no worker has started

#### Scenario: Inspect a stopped project
- **WHEN** the operator invokes `status --json` or `worker list --json` while stopped
- **THEN** each returns one JSON value reporting the persisted state without claiming previously running processes are live
