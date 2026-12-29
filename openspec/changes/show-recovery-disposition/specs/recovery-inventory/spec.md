## ADDED Requirements

### Requirement: Accepted failures remain auditable
Status SHALL count failures with accepted replacements separately within its existing scope. Task lists SHALL retain the failed state and expose the replacement and decision identifiers to operators, project inspectors and direct parents only.

#### Scenario: Explicit acceptance
- **WHEN** an authorized parent or stopped operator accepts a replacement for a failed generation
- **THEN** the matching task row identifies the replacement and decision, and status counts it both as failed and in the resolved subset

#### Scenario: Unresolved or unrelated work
- **WHEN** a substitute merely succeeds, a decision concerns a different generation, or another root falls outside member inspection scope
- **THEN** the inventory does not count that event as a resolution of the visible failed generation or disclose unrelated links
