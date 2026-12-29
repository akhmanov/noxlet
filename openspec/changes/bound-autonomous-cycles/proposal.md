## Why

L10 delivered a reviewed candidate from one brief, but the next outcome still required a new operator assignment. A team should be able to choose its next work for a fixed period, stop when evidence or authority runs out and leave a report the operator can verify after reconnecting.

## What Changes

- Let an operator authorize a bounded series for one coordinator: objective, deadline, total launch allowance and reporting cadence. Start the first cycle immediately when supervision permits.
- Let that coordinator select the next task, defer until a stated check or finish early. Routine cycles need no individual operator approval. Work requiring new authority still stops for the operator.
- Count the entire cycle tree and all cycles against one durable allowance. Prevent overlap, catch-up bursts and replay after uncertainty. Expose status, receipts and periodic local summaries without extra model calls.
- Keep ordinary tasks and fixed repetition distinct. The company owns backlog selection, quality gates and organizational policy. No automatic integration, publication or deployment.

## Capabilities

### New Capabilities

- `bounded-cycles`: durable autonomous continuation across related root tasks with operator controls, resource accounting and local progress reporting.

### Modified Capabilities

None archived. Existing task scheduling remains available for fixed repetition.

## Impact

Proposed CLI, SQLite state, admission, staged member actions, status and reporting changes. A future schema change requires new development state with explicit rollback instructions. This proposal grants no runtime access or live launch allowance. No second daemon, hosted dependency or required company hierarchy.
