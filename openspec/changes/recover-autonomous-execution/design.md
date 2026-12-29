## Context

L11 showed two problems: a hold was indistinguishable from an active parent return, and an ordinary successful sibling did not prove that the manager had verified a substitute. Keep the existing stopped operator override for exceptional cases.

## Goals / Non-Goals

Give the direct parent one bounded recovery path. Preserve failure history, decision attribution and budgets. No automatic replay of project tools, implicit success from model prose, arbitrary delegation to another recipient, session fallback or quota inference.

## Decisions

- Require a named `permissions.recover` subset of `delegate`, pinned and currently loaded. Text-only recipients are eligible. For a trusted project reviewer also require an explicit `recovery: review` declaration pinned and loaded. This is a role contract, not OS isolation. Ordinary project writers, lost ownership, policy and cooldown stay with the operator.
- Map fixed error codes rather than parsing model text. A confirmed text-only transient failure can queue one retry in the failure transaction before releasing the parent wait. No hidden launch or extra budget. Other eligible failures return to the parent. One attempt at recovery per original job, never recursively recover its substitute.
- The parent creates a keyed replacement linked to the exact failed generation, checks its result and explicitly accepts it. The original task stays failed. Use the existing receipt and event transactions as the durable ledger. Recheck at admission, dispatch and acceptance. A crash before commit changes nothing; after commit the receipt and exact IDs survive. No transaction spans a worker invocation.
- Report internal recovery separately from required operator action. An unresolved failure blocks progression to a new root, not a funded manager return. An exhausted policy or missing capable parent needs external review. Preserve the final report and existing operator path.

## Risks / Trade-offs

Project tools run as the host user. Only mark trusted read-only roles. A successful process does not certify the verdict. Never assume a timeout is side-effect-free for a writer. Non-transient provider errors and partial traces are not evidence of a safe automatic retry. Keep an explicit reason for every settlement.
