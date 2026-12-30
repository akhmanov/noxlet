# Choose the right recovery path at a workspace hold

Owner: cpo

State: closed locally · L14 c1/t11 · CEO r3/r4, CPO m9/m11 and t21, CTO m10/m12 and t14, COO m7/m8 and m13/m14

## Origin and priority

After a writer times out, a returning operator wants to preserve its work and continue verification. On `fa81eef2` plus r2 (`093b22df`), human `status` suggests `task inspect` without saying that this releases only that hold. The failed child can still block cycle settlement. [L13 t15](../../openspec/changes/continue-inspected-work/evidence.md) demonstrates why inspected continuation matters; it does not establish that anyone misread this prompt. The [existing procedure](../../docs/cli.md#retry-and-reconciliation) is accurate but separate from the suggested write.

## Acceptance and reconsideration

Before recording anything, identify the job, generation and workspace, verify termination and inspect effects while stopped. Distinguish hold-only release from inspected-revision settlement and find the requirements for a qualifying timed-out cycle child. No guessed eligibility or cycle ID. Contrast the two fixture outcomes, keeping the failed generation and charge, with one draft write through funded continuation. Check delivery, non-timeout, ordinary root, no-hold and multiple-hold cases, watch and machine output, and preserve r2.

CTO owns [technical verification](../../openspec/changes/clarify-workspace-holds/); developer-1 is the only product writer. CPO evaluates the original decision on the freeze. Prefer the guide alone if equally effective or if the hint misleads. No evidence yet of fewer interventions or transfer to non-engineering work.

[Local evaluation](../../openspec/changes/clarify-workspace-holds/evidence.md#product-acceptance-and-allocation): after the guide correction, t19 and t20 passed and t21 distinguished both paths without assistance. Stop this line of work pending an unaided operator comparison.
