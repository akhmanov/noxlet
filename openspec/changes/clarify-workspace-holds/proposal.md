## Why

Human status suggests recording an inspection without explaining that a failed child can still block the cycle. A returning operator needs to distinguish those outcomes before releasing a held workspace (L14 r3).

## What Changes

- Explain the limited effect of `task inspect` beside each hold in human status and watch.
- For timed-out tasks only, direct the operator to inspected-revision requirements without judging eligibility.

## Capabilities

### New Capabilities

- `workspace-hold-guidance`: distinguish release from settlement at the point of inspection.

### Modified Capabilities

None.

## Impact

R1: human status renderer, existing fixture tests and relevant operator documentation. No change to execution, recovery rules, stored state, grants, dependencies or status machine output. Preserve r2 assignment timeout inspection.
