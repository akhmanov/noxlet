## ADDED Requirements

### Requirement: Inspect worker usage across a request
The report SHALL identify model steps, tool events, cache reads and writes by attempt, member route and root request, distinguishing missing measurements from reported zeroes.

#### Scenario: Multiple steps in one launch
- **WHEN** a worker uses a tool and finishes a second model step
- **THEN** the launch counts once, both steps and the tool event are visible, and cache counters are summed separately from input and output

#### Scenario: Partial history or mixed adapters
- **WHEN** one acknowledged launch lacks a metric or a previous version did not record it
- **THEN** the total is unknown while the known subtotal and coverage remain visible, including across restart and retry

### Requirement: Safe failure classification
The runtime SHALL reject malformed or invalid terminal payloads with bounded diagnostic codes without persisting raw responses or granting permission.

#### Scenario: Rejected payload
- **WHEN** a response is not a single JSON document, has an unsupported status, violates the schema or fails an evidence, decision or question constraint
- **THEN** the task and report expose the applicable failure code and no result, child assignment, decision or operator grant is inferred

#### Scenario: Failed process
- **WHEN** a process returns a valid payload but exits unsuccessfully
- **THEN** process failure takes precedence over the payload and observed usage cannot change that outcome
