## ADDED Requirements

### Requirement: Discoverable authority
Noxlet SHALL identify the member, assignment, allowed contacts and effective operations from the active attempt. It SHALL refuse unavailable operations without silently increasing privileges.

#### Scenario: One CLI reflects the active caller
- **WHEN** an operator and two members with different contacts inspect `whoami`, `--help` and nested command help
- **THEN** common operations use the same syntax, each sees its own effective authority and unavailable operations are hidden or marked unavailable
- **AND** invoking an unavailable operation directly still fails at the authority boundary

#### Scenario: A text-only member answers
- **WHEN** an OpenCode or Claude Code member with `tools: none` receives a question
- **THEN** it can answer in plain text without shell access or a member command channel

#### Scenario: An expired caller runs a command
- **WHEN** a caller uses a context for a stopped or superseded attempt
- **THEN** the request fails without a write or fallback to operator mode

#### Scenario: A coordinator lacks the required tools
- **WHEN** the requested interaction mode cannot run with the selected adapter and grants
- **THEN** Noxlet reports the missing capability before launching work and does not enable a shell

#### Scenario: Member attempts operator control
- **WHEN** a member attempts to approve its own work or change supervisor, trust or resource settings
- **THEN** the operation is refused even when the member is the default recipient

### Requirement: Scoped operational context
An authorized member SHALL be able to inspect relevant tasks, results, discussion, decisions and accounting without an operator copying them. The projection SHALL honor pinned and current authority and separate per-root limits, outside allowances and unmeasured usage.

#### Scenario: Lead inspects remaining work
- **WHEN** a lead reads an authorized request with a failed generation, a subsequent success and incomplete usage
- **THEN** it sees the current outcome and prior failure, counts launches including children and resumptions once, and sees no inferred subscription balance

#### Scenario: Unrelated discussion
- **WHEN** a caller without access supplies another thread's ID or requests a broad report
- **THEN** neither direct reads nor aggregate projections expose unauthorized content

#### Scenario: Revise a decision
- **WHEN** an authorized member supersedes a prior choice with alternatives and a reason
- **THEN** the original remains attributable, the new choice is current and any pending approval remains unanswered
