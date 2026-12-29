## ADDED Requirements

### Requirement: Independent checks keep distinct outcomes
Company coordinators SHALL prefer a single wait for two ready independent checks and retain each receipt and verdict.

#### Scenario: Blocking review
- **WHEN** testing succeeds but review reports a blocker on the same candidate
- **THEN** the coordinator holds acceptance, verifies the correction and repeats affected checks on the new revision

#### Scenario: Partial handoff
- **WHEN** only one assignment is confirmed or a prior result can change the next brief
- **THEN** the coordinator preserves confirmed work, resolves ambiguity before replay and does not treat the pair as complete

### Requirement: Traced cycle evaluation
COO SHALL use measured costs and coverage to propose a reversible improvement or identify missing evidence.

#### Scenario: Active audit
- **WHEN** the current audit has no final measurements
- **THEN** the analysis identifies its cutoff and the operator accounts for remaining work after shutdown
