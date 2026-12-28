## ADDED Requirements

### Requirement: Avoid redundant message bodies
The runtime SHALL send one copy of the active delivery body and one copy of a correlated consultation answer when the same message also appears in recent history.

#### Scenario: Repeated content and lost session
- **WHEN** two different posts have identical bodies and no native session is available
- **THEN** both posts retain their identity and content in the supplied context, and the active body is not also copied into its own history item

#### Scenario: Resumed caller
- **WHEN** a waiting task resumes after a member reply
- **THEN** the matching consultation outcome and message links are preserved, unrelated replies remain intact, and no new invocation is needed to reconstruct the answer
