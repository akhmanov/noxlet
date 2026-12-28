## ADDED Requirements

### Requirement: Offline operator guide
The executable SHALL teach an external operator how to inspect, configure, run, verify and recover a team without a source checkout or network documentation.

#### Scenario: Before configuring a project
- **WHEN** an external caller invokes `guide` even without a readable project
- **THEN** the CLI prints Markdown or equivalent JSON with no project state or adapter activity

#### Scenario: Independent operator
- **WHEN** a new operator has only the binary, a permitted model and a local adapter
- **THEN** the operator can configure a team, complete and verify an assignment and distinguish delegated decisions from human-reserved approvals

### Requirement: Optional project skill
The repository SHALL provide `skills/noxlet/SKILL.md` for project-scoped installation through the external Skills CLI, independently of the Noxlet binary.

#### Scenario: Install for OpenCode
- **WHEN** an operator selects `noxlet` from the repository's `skills/` directory with `npx skills add` in a target project
- **THEN** the project receives `.agents/skills/noxlet/SKILL.md` without Noxlet editing team or host configuration

#### Scenario: Restricted caller
- **WHEN** a member requests the external operator guide through the member CLI
- **THEN** the CLI applies the existing member restriction before dispatch

#### Scenario: Existing worker catalog
- **WHEN** a team uses wildcard skills or already has a worker skill named `noxlet`
- **THEN** installing the marked operator skill does not change the worker catalog or introduce duplicate definitions
