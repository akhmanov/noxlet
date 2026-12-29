## ADDED Requirements

### Requirement: Verbose discussion identifies only recorded task targets

Human operator `thread show ID --verbose` SHALL identify each post's original recorded task ID on that post alone, preserving order, text, recipients, replies and delivery details. The label SHALL NOT imply current revision, delivery, receipt, use or approval.

#### Scenario: Corrections change assignments
- **WHEN** two tasks share a discussion and the operator swaps the targets of two corrections between otherwise identical cases
- **THEN** each verbose view identifies both actual targets even without deliveries and adds no task label to an intervening ordinary post

#### Scenario: Addressing and context are independent of scope
- **WHEN** a scoped question has a recipient and an unscoped reply
- **THEN** the question shows both its task and recipient and the reply retains its reply link without inheriting the task

#### Scenario: No recorded targets
- **WHEN** the discussion contains only unscoped posts
- **THEN** its verbose rendering is unchanged even if a task shares the thread or is mentioned in the text

### Requirement: Inspection remains read-only and operator-specific

Task attribution SHALL leave default text, JSON with or without verbosity, member context and execution unchanged.

#### Scenario: Repeated inspection while stopped
- **WHEN** an operator repeats verbose inspection with supervision stopped
- **THEN** the same targets appear without new events, deliveries or attempts

#### Scenario: Alternate output modes
- **WHEN** the same discussion is read without verbosity or with JSON including combined verbose and JSON flags
- **THEN** the existing output is preserved without additional task metadata
