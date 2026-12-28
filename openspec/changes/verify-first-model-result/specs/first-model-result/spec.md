## ADDED Requirements

### Requirement: First supervised result
The guide SHALL let an operator configure the starter worker, identify a single queued assignment, inspect its result and stop without interrupting an active run.

#### Scenario: Slow worker
- **WHEN** startup succeeds while the first assignment is still running
- **THEN** the example distinguishes readiness from completion and shows the actual result before shutdown

#### Scenario: Missing operator settings
- **WHEN** the worker lacks project trust or a model
- **THEN** startup fails without consuming the assignment and the guide explains how to correct the settings without adding another task

#### Scenario: Independent acceptance
- **WHEN** the operator exercises the verified path in a clean starter project
- **THEN** only the intended task runs, its output matches the expected answer and the stopped supervisor reports no workers
