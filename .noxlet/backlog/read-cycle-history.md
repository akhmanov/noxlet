# Decide whether a recorded failure still needs attention

Owner: cpo · State: accepted locally (r6) · Priority: R1, L14 c1/t23, CEO r5 (CPO m15/m17, CTO m16/m18, COO m13/m14)

## Origin and objective

[L11 t17](l11-operations.md) failed twice; [settlement](../../openspec/changes/bound-autonomous-cycles/evidence.md) identified generation 2. That shows why identity matters, not that anyone misread history. On r4 a returning operator cannot distinguish repeated observations from another failed generation by job and state alone. The shared renderer can still advise keeping supervision running for a past recovery. Existing JSON plus current `cycle show` works for scripts.

## Acceptance and next condition

From human history alone, identify three observations of the same failure text as generations 1, 1, 2 (two distinct failed generations), including cursor replay. Recognize historical ownership, check current state and decline intervention after settlement. Never infer a launch or eligibility. Depend only on recorded fields; preserve live advice and r2/r4.

[Verification](../../openspec/changes/distinguish-cycle-history/evidence.md): t27 reproduced both defects, t28/t29 passed and t26 confirmed the gate. CPO t30 identified all three observations without JSON and declined intervention after one current-state check. Reopen if an unaided returning operator needs JSON for identity or mistakes past ownership for current instructions.
