## ADDED Requirements

### Requirement: Homebrew development installation
The separate tap SHALL install Noxlet from the current `main` branch via Homebrew without a manually cloned checkout.

#### Scenario: Clean installation
- **WHEN** an operator runs `brew install --HEAD akhmanov/tap/noxlet`
- **THEN** Homebrew builds the locked source and the installed CLI can read its guide and queue an assignment offline

#### Scenario: Update an existing development build
- **WHEN** the operator checks the upgrade instructions
- **THEN** the instructions cover fetching the latest HEAD and identifying a shadowing executable
