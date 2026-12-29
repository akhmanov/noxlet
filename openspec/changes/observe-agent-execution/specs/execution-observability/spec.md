## ADDED Requirements

### Requirement: Inspect execution without content
The supervisor SHALL collect optional per-attempt detail only when started with tracing, separate from ordinary reports and event payloads.

#### Scenario: Completed attempt
- **WHEN** a traced worker runs a tool, calls member commands and exits with a valid result
- **THEN** the operator can reconcile final prompt component sizes, ordered step counters, tool categories and separate command counts, response bytes, failures and durations by generation
- **AND** measurements contain no arguments, free-form tool identifiers, outputs or credentials

#### Scenario: Unmeasured or invalid stream
- **WHEN** a launch is untraced, interrupted, missing a measurement or has invalid adapter output
- **THEN** unavailable details remain unknown and the report neither changes acceptance nor replays work

### Requirement: Scoped efficiency reports
The CLI SHALL offer the same detailed selectors to operators and members within their existing report scope.

#### Scenario: Returning coordinator
- **WHEN** a task resumes with earlier child results and is inspected after shutdown
- **THEN** the report distinguishes repeated inline result bytes, native session resumes, queue delay, worker time and failed or retried work, with coverage

#### Scenario: Unauthorized filter
- **WHEN** a root-scoped member selects a job outside that root
- **THEN** no rows, counts or command metrics from that job are disclosed
