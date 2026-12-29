## 1. Bound recovery

- [x] 1.1 Reproduce L11-style failure and classify outcomes and uncertain effects with scoped inspection.
- [x] 1.2 Enforce explicit pinned and current recovery permissions, safe recipient types and a single budgeted transient retry.

## 2. Make handoffs durable

- [x] 2.1 Support keyed replacement of an owned failed child and explicit acceptance with exact generation, result, audit reason and lineage.
- [x] 2.2 Show manager recovery separately from operator holds and preserve failure history across restart, revocation and settlement.

## 3. Verify and hand off

- [x] 3.1 Rehearse injected failures, budget, replay, escalation and operator fallback with isolated fixture workers.
- [x] 3.2 Update leadership and CLI guidance; review, run `just check` and record evidence and gaps.
