## ADDED Requirements

### Requirement: Exclusive bounded supervisor
Foreground and background execution SHALL use the same project ownership, admission and shutdown rules.

#### Scenario: Concurrent start
- **WHEN** `run` and `start` compete for a project
- **THEN** at most one supervisor can dispatch work and the loser reports existing ownership

#### Scenario: Capacity and pause
- **WHEN** capacity is exhausted or the operator pauses admission
- **THEN** queued work stays queued and existing workers may finish; admission resumes only when capacity and policy allow it

#### Scenario: Stop and restart
- **WHEN** a background supervisor stops and the operator starts it again
- **THEN** admission waits for reconciliation and already completed tasks are not launched again

### Requirement: Worker outcomes
Noxlet SHALL scope OpenCode invocations to a trusted project, configured model and owned attempt and validate outcomes before completing tasks.

#### Scenario: Provider is unavailable
- **WHEN** OpenCode reports an exhausted allowance
- **THEN** the operator can identify the blocked route and no automatic paid fallback occurs

#### Scenario: False success
- **WHEN** a worker prints success but exits unsuccessfully or lacks a valid terminal payload
- **THEN** the task is not marked done and the failure is observable without exposing credentials

#### Scenario: Lost supervisor
- **WHEN** the supervisor dies after spawn and recovery cannot establish whether the child still owns the work
- **THEN** the task is held for reconciliation, stale reports cannot complete a later attempt and no duplicate writer is started
