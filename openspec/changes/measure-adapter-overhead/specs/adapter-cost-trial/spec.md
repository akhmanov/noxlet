## ADDED Requirements

### Requirement: Controlled adapter comparisons
The evaluation SHALL separate prompt bytes, observed provider usage, tool activity and worker launches and record the result of each acceptance check.

#### Scenario: Equivalent execution
- **WHEN** a fixed request is run directly and through the controller on the same route
- **THEN** the comparison identifies which inputs are byte-identical, validates the answer and records available measurements without treating absent fields as zero

#### Scenario: Optional context
- **WHEN** tool access, project instructions, skill selection or session reuse changes
- **THEN** the trial reports the applicable control and distinguishes evidence from inference

#### Scenario: Coordination overhead
- **WHEN** the same known handoff is submitted as delegation and as an explicit dependency
- **THEN** launch counts, operator submissions, intermediate and final results and verification gaps are reported for both paths

#### Scenario: Incomplete execution
- **WHEN** a run fails or returns an incorrect result
- **THEN** it remains visible as a failed comparison and is excluded from successful cost claims
