## ADDED Requirements

### Requirement: Correctable work requests
Operator and member intake SHALL support separate short titles and bounded multiline briefs. Member commands SHALL validate before applying an effect and return actionable errors without requiring the worker to exit.

#### Scenario: Detailed Russian assignment
- **WHEN** a permitted caller submits a short label and an 8,527-byte multiline UTF-8 brief through stdin
- **THEN** the recipient receives the complete brief once and the task list stays concise
- **AND** changing only the body cannot reuse an earlier approval for that assignment

#### Scenario: Repair a refused request in place
- **WHEN** a member submits a title over the byte limit, then corrects it within the same invocation
- **THEN** the first response identifies the field, measured size, limit and remedy without echoing content, and only the corrected request creates a child

#### Scenario: Receipt lost after commit
- **WHEN** a permitted caller repeats the same keyed operation in a later generation of the same assignment revision
- **THEN** the original receipt is returned without duplicate work, messages or decisions; different input under that key conflicts

### Requirement: Release capacity while waiting
Members SHALL be able to submit independent work, send messages, request correlated advice or operator input, and yield to an owned dependency without occupying a worker slot. A wait SHALL respect limits and reject cycles and unrelated receipts.

#### Scenario: One-slot conversation spans a restart
- **WHEN** a parent yields to a child, the child asks the operator, and the operator answers while stopped
- **THEN** admission after restart completes the child and resumes the parent exactly once with the relevant result and decision, ignoring unrelated replies

#### Scenario: Target finishes before yield commits
- **WHEN** a child succeeds or fails before its parent finishes registering a wait
- **THEN** the parent receives the committed disposition once without stalling or re-executing the child

#### Scenario: No room to resume
- **WHEN** a requested handoff cannot reserve the required launches
- **THEN** it is refused before creating unfinishable work and the caller can still complete its current attempt

### Requirement: Ordinary answers and explicit lifecycle operations
Noxlet SHALL accept ordinary final text for tasks and replies without interpreting model text as commands. It SHALL support explicit completion, failure and yield with one fenced terminal intent per attempt. It SHALL retain adapter stream validation and require successful process exit before committing successful work.

#### Scenario: Report contains JSON examples
- **WHEN** a worker returns valid plain text containing or consisting of an example delegation object
- **THEN** Noxlet stores it as content without delegating, sending a message or approving work

#### Scenario: Long result or refused result
- **WHEN** a worker submits a 10 KiB report within the documented bound
- **THEN** the full result is retrievable without truncation and the summary stays bounded
- **AND** a blank, invalid or oversized explicit submission gets a distinct diagnosable refusal that can be corrected before exit

#### Scenario: Worker exits unsuccessfully after staging
- **WHEN** a worker stages completion or a wait then crashes, loses ownership or reports a conflicting terminal action
- **THEN** a conflicting action cannot replace the intent, a crash cannot certify success and an uncertain exit requires reconciliation before replay

#### Scenario: Recover a failed synthesis
- **WHEN** a final response is rejected after children, consultations and a recorded choice have committed
- **THEN** an authorized synthesis-only follow-up can reference those receipts without repeating previous actions or revealing the rejected payload
