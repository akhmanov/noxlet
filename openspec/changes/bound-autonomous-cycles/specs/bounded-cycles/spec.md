## ADDED Requirements

### Requirement: Operator-owned series
Only an operator SHALL be able to create a finite grant for a named coordinator with an objective, absolute expiry, shared launch ceiling and report cadence. The series SHALL preserve its authority and original receipt across restart.

#### Scenario: Creation receipt lost
- **WHEN** creation commits while stopped and the operator repeats the same key and parameters
- **THEN** the CLI returns the original series and first root without another assignment or process launch
- **AND** different parameters with that key are refused without changing the grant

#### Scenario: Member seeks more authority
- **WHEN** a member attempts to create, renew, extend, cancel or redirect a series
- **THEN** the command is refused and neither scope nor remaining time or allowance increases

### Requirement: Coordinator-directed progression
The current coordinator root SHALL be able to select a next brief, defer a review or finish without routine human approval. A successor SHALL require successful fenced completion and settlement of the entire preceding tree.

#### Scenario: One goal produces two outcomes
- **WHEN** a coordinator stages a next brief and its root and all descendants succeed within the grant
- **THEN** one successor is created for the same coordinator with the objective, previous outcome and remaining allowance
- **AND** after the second coordinator finishes no further task is admitted or integration or publication authorized

#### Scenario: Pending child or ambiguous effect
- **WHEN** a parent completes while a child awaits an answer, a delivery remains active or a prior effect needs reconciliation
- **THEN** no successor runs until the unresolved work is settled and the grant is rechecked

#### Scenario: Lost receipt and restart
- **WHEN** a coordinator repeats an identical keyed choice or supervision restarts after successor creation
- **THEN** at most one successor exists, the completed root is not replayed and a conflicting choice is refused

#### Scenario: Invalid terminal action
- **WHEN** a child requests continuation, a caller is stale, a generation exits unsuccessfully or only plain text suggests more work
- **THEN** no successor is authorized by that request or text

#### Scenario: Explicit replacement after a failed check
- **WHEN** the stopped operator identifies a failed child generation and a later completed replacement under the same parent and member
- **THEN** an operator decision and event settle that failure without rewriting its history, repeating work or refunding a charge
- **AND** a stale generation, unrelated replacement or member-issued resolution is refused

### Requirement: Shared admission limits
The supervisor SHALL enforce both root and series limits for every attributable generation, including advice, retries, resumptions and uncertain starts, and protect existing reservations under concurrent requests.

#### Scenario: One slot and four launches
- **WHEN** a four-launch grant funds a coordinator, two independent children and its return
- **THEN** all four can run exactly once and no additional delivery, retry or successor can consume a fifth launch
- **AND** unrelated operator work cannot borrow or replenish the grant

#### Scenario: Pause, cancel or expiry
- **WHEN** a queued descendant or deferred successor becomes due while paused, cancelled or expired
- **THEN** it cannot start by the general claim path, and restarting or answering an old question cannot extend the grant
- **AND** pausing can be reversed only while otherwise eligible; cancellation and expiry remain terminal

### Requirement: Durable operator reports
The supervisor SHALL record local progress without requiring a model launch. Reports SHALL distinguish charged, acknowledged, reserved and remaining work, unknown measurements, pending decisions and explicit reasons to wait or stop.

#### Scenario: Operator returns after missed intervals
- **WHEN** supervision restarts after several missed periods
- **THEN** at most one catch-up snapshot covers the gap and at most one already-authorized review is admitted
- **AND** reading the report twice or continuing after a cursor never schedules work

#### Scenario: No capacity for a reporter
- **WHEN** the slot is occupied or the allowance is exhausted
- **THEN** a due snapshot does not need a free worker or consume a launch, and the final settled report appears once
