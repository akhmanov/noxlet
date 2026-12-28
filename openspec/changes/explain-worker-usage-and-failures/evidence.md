# Worker observations and direct feasibility · 2026-12-28

Working candidate on `change/explain-worker-usage-and-failures`, base `68f32f5`, macOS. No schema change or new dependency.

## Runtime and CLI

`just --command cargo test --locked --test control_loop -- payload_failure_codes report_counts_steps report_keeps_child mixed_team_uses worker_rejects_mixed` failed five scenarios on the base, then passed with the new implementation. The fixture returned two step finishes and one tool event for one launch, 18 input and 5 output tokens, 18 cache reads and zero cache writes. An invalid read count and missing write count in another launch left those totals unknown. Inspected both `report` and `report --json`; group deliveries share a root, and a child's failed attempt and later retry both contribute to the parent request. Old events without counts remain readable. Claude cache fields were verified with a fixture, not paid inference.

Reproduced malformed and duplicated JSON, unknown status, extra fields, numeric evidence, empty evidence, invalid decisions and invalid questions. Error codes are fixed strings. A fixture sentinel in output and tool arguments appeared in neither reports nor the log. Bad payloads produced no result, child, question or decision. A nonzero exit took precedence. The [earlier skill failure](../measure-adapter-overhead/evidence.md) has no retained raw output; these counterexamples do not identify its precise cause.

Review found that a separate usage parser could attribute counters to an invalid mixed-session stream. A failing test demonstrated it. OpenCode counts now come from the validated stream parser. The supervisor also drops usage on a conflicting resumed session; a separate failing regression confirmed that boundary. An injected abort on `worker.measured` rolled back the observation, left the attempt needing reconciliation and did not publish a result. Interrupted launches report unknown counters. Measurement alone cannot grant approval or bypass the generation fence.

## Authorized Sol feasibility trial

A local fixture rehearsed the two controller cases. An external coordinator used a pinned candidate, a disposable project, isolated `NOXLET_HOME` and worker home, one slot and one run per assignment. One `worker` on `niner/cx/gpt-6.2-sol` without explicit effort ran two tool-denied tasks through OpenCode 2.5.1. A separate, non-streaming HTTPS request used the same configured OpenAI-compatible provider and model with the exact first prompt as one user message, no tools and a 256-token output cap. There were three live invocations, no retries, route changes or operator answers. The direct request did not run through a Noxlet adapter. All returned the expected string `37` for the sum of 18 and 19. The supervisor stopped after each assignment and temporary state was removed.

| Path | Prompt bytes | Reported input | Cache read / write | Output | Observed ms |
| --- | ---: | ---: | --- | ---: | ---: |
| Noxlet → OpenCode | 677 | 12,217 | 0 / 0 | 30 | 3,321 |
| Direct HTTPS, HTTP 200 | 677 | 2,635 | unknown | 14 | 1,748 |
| Noxlet → OpenCode, explicit `brief` skill | 2,514 | 12,642 | 0 / 0 | 14 | 2,608 |

Both Noxlet attempts reported one step and zero tool events. The skill body matched the prior synthetic example but this run denied project tools; it did not reproduce `invalid_payload`. The first pair differed by 9,582 reported input tokens (78.4%). Direct `prompt_tokens` and OpenCode `tokens.input` can have different accounting semantics. No direct cache breakdown or verified price; zero adapter cost is not billing evidence. Timings compare one HTTP request to an entire adapter process. The live sample preceded the final mixed-session fixes. No inference-quality, production transport, credentials lifecycle, retry or Linux qualification is implied.

## Verification

`just check` passed formatting, Clippy, 82 control-loop tests, 11 project tests and 17 strict OpenSpec validations. The final CLI smoke check showed one two-step request, one `payload_schema` failure and route coverage `18 known (1/2)` for cache reads. See [the report contract](../../../docs/cli.md#reading-a-report).
