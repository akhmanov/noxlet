## ADDED Requirements

### Requirement: Reusable skills and member definitions
The system SHALL support project Agent Skills, configured external directories and a documented subset of native member definitions without copying them into a Noxlet-specific format.

#### Scenario: Existing team resources
- **WHEN** a member uses a skill from `.agents/skills/` or a configured `.opencode/skills/` directory
- **THEN** inspection identifies its source, activation preserves relative resources without duplicate instruction loading and no extra tool grant is issued

#### Scenario: Conflicts and missing skills
- **WHEN** a required skill is missing or multiple same-priority definitions conflict
- **THEN** inspection identifies the unresolved name and affected sources before dispatch

### Requirement: Portable execution settings
The operator SHALL be able to select available profiles across adapters independently of member instructions and inspect effective settings with their origin.

#### Scenario: Local routing
- **WHEN** two operators use different authorized local adapters and models for the same project member
- **THEN** each sees their own effective settings, retains project identity and cannot reuse an incompatible technical session

#### Scenario: Unsupported adapter option
- **WHEN** a selected adapter cannot honor the requested execution settings
- **THEN** dispatch fails explicitly without silent substitution
