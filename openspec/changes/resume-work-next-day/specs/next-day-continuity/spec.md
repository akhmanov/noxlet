## ADDED Requirements

### Requirement: Recover a waiting assignment on a subsequent day
The acceptance trial SHALL recover the original context and reason for a decision through the CLI after a real overnight stop, without relying on a native model session.

#### Scenario: Operator returns
- **WHEN** a member has completed a decision and another has asked for clarification and the operator returns on the next local date
- **THEN** the stopped CLI identifies the decision, reason, pending question and previous attempts before any new launch

#### Scenario: Single continuation
- **WHEN** the operator answers offline and restarts the supervisor
- **THEN** only the waiting task advances by one generation, the result reflects the earlier discussion, decision and answer, and no completed work is replayed
