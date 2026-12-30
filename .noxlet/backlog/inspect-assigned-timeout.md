# Identify an assignment's timeout cap before restart

Owner: cpo

State: closed locally · L14 c1/t1 · CEO r1/r2, CPO m1/m6 and t9, CTO m2/m4 and t5, COO m3/m5 and m7/m8

## Origin and priority

A returning operator has raised a writer's timeout. Which queued assignments still carry the old ceiling? On `fa81eef2` the current team setting cannot answer that, ordinary verbose task detail omits it, and an unset JSON assignment value implicitly means 300 seconds. [L13](../../openspec/changes/continue-inspected-work/evidence.md) and [L11](l11-operations.md) show that a timeout can require intervention, not that a configuration mistake caused either timeout. A writer failure can now hold other work. Prioritize a stopped, read-only check over asking operators to interpret omitted values or spend a launch to learn the limit.

## Acceptance and disposition

From human verbose task detail alone identify both same-member assignments by ID before startup: default 300 then 900 seconds, and explicit 120 then 900. Require 2/2 per pair, no extra lookups for the ceiling, no new work or charges. With a 900-second assignment shortened at startup to 1, keep 900 distinct from the acknowledged 1. Check concise, narrow, approval and JSON controls. See [the owning change](../../openspec/changes/show-assigned-timeout/). Only developer-1 edits product files; CTO owns delivery and independent checks, CPO evaluates the original scenario on the freeze.

Retain the JSON procedure if coverage fails or it proves equally reliable in an unaided comparison. No measured frequency, time saving or avoided timeout. Reassess transfer to a returning editor with slow fact-checks before claiming broader demand.

[Local evaluation](../../openspec/changes/show-assigned-timeout/evidence.md#product-acceptance-and-allocation): 4/4 correct with no extra ceiling lookups or assistance. Both independent verdicts passed on the accepted candidate. No integration or release decision.
