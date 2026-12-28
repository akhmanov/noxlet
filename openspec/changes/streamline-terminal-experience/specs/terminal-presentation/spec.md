## ADDED Requirements

### Requirement: Consistent human output
The CLI SHALL render human lists and details with legible labels, compact receipts and actionable errors while preserving structured output.

#### Scenario: Inspect a team
- **WHEN** names and models differ in width
- **THEN** the default recipient appears first, columns align by display width or stack on narrow terminals and technical sources are available in details

#### Scenario: Return to work
- **WHEN** tasks, deliveries and questions exist
- **THEN** status shows work and attention, task views show relationships, and question and discussion views preserve the IDs and context needed to act

#### Scenario: Noninteractive clients
- **WHEN** output is redirected, colors are disabled or JSON is requested
- **THEN** redirected output has no decorative controls, `NO_COLOR` suppresses color and JSON and event streams retain their contracts
