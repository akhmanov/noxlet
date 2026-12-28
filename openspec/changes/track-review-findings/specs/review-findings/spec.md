## ADDED Requirements

### Requirement: Durable independent findings
Noxlet SHALL retain individually identified objections, expose their origin and history, and require independent verification before accepting work.

#### Scenario: Partial correction
- **WHEN** a reviewer verifies one of two items and requests further correction
- **THEN** the remaining item reaches the developer and both items and their evidence remain inspectable after restart

#### Scenario: Unverified approval
- **WHEN** approval omits an outstanding item or claims a different gate's finding
- **THEN** no commit or successful task outcome is produced

### Requirement: Bounded escalation
Noxlet SHALL preserve an exhausted engineering candidate for an explicit operator decision, with at most one advisory lead diagnosis per escalation.

#### Scenario: Offline continuation
- **WHEN** an operator explicitly selects continuation while stopped
- **THEN** one correction cycle can use the unchanged candidate, with checks and independent acceptance still mandatory

#### Scenario: No automatic grant
- **WHEN** a recommendation, discussion, invalid answer or stale candidate is observed
- **THEN** none can silently authorize execution or an increase in the correction budget
