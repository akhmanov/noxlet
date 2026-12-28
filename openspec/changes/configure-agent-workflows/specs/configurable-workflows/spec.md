## ADDED Requirements

### Requirement: Project-defined teams
Noxlet SHALL execute a pinned ordered workflow with project-defined role IDs independently of their names.

#### Scenario: Non-software handoff
- **WHEN** an operator queues a text task with multiple producers and a rejecting gate, edits the role files and restarts
- **THEN** each step uses the original instructions, the declared correction target receives the feedback, and only the accepted output is published without Git

#### Scenario: Invalid workflow
- **WHEN** a role is missing, a step is ambiguous or a return target is not an earlier producer
- **THEN** the CLI refuses intake without creating a task or running a worker

### Requirement: Optional presets and execution adapters
Noxlet SHALL offer editable research and software starters without requiring either for ordinary work or granting execution privileges from project files.

#### Scenario: Safe initialization
- **WHEN** a preset is installed into a project with an edited role
- **THEN** the existing file is preserved and the conflict is reported

#### Scenario: Delivery without a Python probe
- **WHEN** an explicitly authorized Git workflow uses custom role names and only an independent approval step after the author
- **THEN** pinned checks and approval remain mandatory but a Python probe is not required
