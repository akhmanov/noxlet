## ADDED Requirements

### Requirement: Inspect request outcomes across attempts
The report SHALL identify attempts by request, job, generation and member, and surface failed, interrupted or unresolved work beside the root result without modifying that result.

#### Scenario: Successful parent with a failed child
- **WHEN** a child writes an artifact then fails and the parent completes after verification
- **THEN** the terminal and JSON reports show both the parent result and the failed child, including its generation and recorded error even after a later retry succeeds

#### Scenario: Missing acknowledgement
- **WHEN** a supervisor disappears while a job is running
- **THEN** the report shows the uncertain attempt as requiring reconciliation and cannot count an approval placeholder as a worker run

### Requirement: Honest usage accounting
The report SHALL distinguish measured and unknown token counts, costs, and prompt sizes for each attempt, including deliveries, without disclosing worker prompts or credentials.

#### Scenario: Partial route data
- **WHEN** one invocation reports usage and another on that route does not
- **THEN** the complete total remains unknown, the known amount and coverage are available and the individual attempts are distinguishable
