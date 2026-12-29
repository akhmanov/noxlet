## ADDED Requirements

### Requirement: Bounded failure handling
The runtime SHALL preserve every failed attempt and distinguish transient, model, execution, uncertain and policy failures. Only explicitly authorized, safe text-only child transients SHALL receive at most one automatic retry, using existing capacity and preserving the parent wait.

#### Scenario: Transient child
- **WHEN** a waiting parent has a recovery grant, the text-only child encounters a confirmed transient provider error and a launch is available
- **THEN** exactly one additional generation is queued and charged on claim, and the parent resumes only after its outcome

#### Scenario: Unknown effects or exhausted capacity
- **WHEN** the worker may have written, ownership is lost, the route is throttled, the retry fails or insufficient budget remains
- **THEN** no automatic retry is granted and inspection explains the limiting condition without clearing uncertainty

### Requirement: Explicit replacement and verification
The direct authorized parent SHALL be able to issue one keyed replacement and settle a failed child only by accepting its successful linked replacement with a recorded reason.

#### Scenario: Replacement succeeds
- **WHEN** an authorized parent issues the same request twice, waits and accepts the matching result
- **THEN** only one replacement is created, both directions are inspectable and the cycle can settle without erasing the original failure

#### Scenario: Invalid authority or result
- **WHEN** the generation, parent, recipient, current grant or replacement does not match, or the replacement has failed
- **THEN** the action is refused and no work or settlement is silently created

### Requirement: Distinguishable escalation
Cycle inspection SHALL distinguish internal recovery from operator intervention and preserve visible evidence for the next owner.

#### Scenario: Parent can still act
- **WHEN** an eligible failed check has a funded returning manager
- **THEN** monitoring shows manager recovery rather than an operator hold, and no new root is admitted until disposition

#### Scenario: Escalation
- **WHEN** the manager cannot complete safe recovery or an explicit reserved decision is pending
- **THEN** the cycle indicates operator attention with the responsible job or decision and does not silently continue the series
