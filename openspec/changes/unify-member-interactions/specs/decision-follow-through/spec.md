## ADDED Requirements

### Requirement: Find the result after answering
The human CLI SHALL identify the assigned member for pending approvals and direct an operator to the relevant work after resolving a question. It SHALL distinguish answer acceptance from task completion and preserve operator decision JSON.

#### Scenario: Approve an unrelated second task
- **WHEN** the operator reviews and approves `d1` for `t2` assigned to `editor` while `t1` is unrelated
- **THEN** the pending view names `editor` and the receipt points to `noxlet task show t2` without directing the operator to `t1` or claiming the work is finished

#### Scenario: Resolve a delegated question offline
- **WHEN** `t2` is a child of `t1` and its question is answered while stopped
- **THEN** the answer receipt and later decision inspection identify both `t2` and its parent `t1`, including after restart, without asserting either has completed
