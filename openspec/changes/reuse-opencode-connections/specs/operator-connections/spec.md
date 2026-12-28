## ADDED Requirements

### Requirement: Choose a reusable fallback
Operators SHALL be able to select a user default from OpenCode models or provide a model ID manually, keep setup local, or skip.

#### Scenario: Another project
- **WHEN** a new project with no explicit model uses the same user settings
- **THEN** team inspection shows the user default and source without executing a provider, and start still requires trust

#### Scenario: Override and reset
- **WHEN** a project saves a fallback or a member specifies a model
- **THEN** the more specific value wins and removing the user default leaves those values intact

### Requirement: Isolate consented connections
The CLI SHALL reuse only an explicitly selected provider through OpenCode while retaining separate project worker homes and no personal shell or unrelated configuration.

#### Scenario: Requested reuse
- **WHEN** the operator selects an existing provider and confirms reuse
- **THEN** authorized startup provisions its connection without another login, without exposing auth payloads in diagnostics or reports

#### Scenario: Transfer failure
- **WHEN** an export or import fails
- **THEN** no partial default or worker is published and the operator can retry explicitly
