## ADDED Requirements

### Requirement: Only answerable grants solicit a decision
An unanswered question belonging to a closed or expired series SHALL remain readable as closed without soliciting a response or admitting discussion. A paused, unexpired series SHALL still accept answers.

#### Scenario: Operator returns after closure
- **WHEN** a waiting question's series is cancelled or expires with the supervisor stopped
- **THEN** live pending counts and new cycle snapshots omit it, direct inspection preserves its text without an answer prompt, and neither a comment nor an answer can reopen the task

#### Scenario: Other work remains actionable
- **WHEN** the same thread contains an independent approval or the series is paused before expiry
- **THEN** those open decisions remain visible and answerable; previously answered questions retain their recorded answers
