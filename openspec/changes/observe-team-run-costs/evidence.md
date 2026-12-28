# Run accounting and handoffs · 2026-12-28

Working diff on `change/observe-team-run-costs`, macOS, base `6753128`. Schema 16 retained. The [previous trial](../dogfood-autonomous-team-development/evidence.md) reported an incomplete developer total after a timeout.

## Boundary checks

- New CLI tests first reproduced absent exception and attempt data after a child failure and owner loss. The fixture writes an artifact then exits unsuccessfully. The parent checks the artifact and finishes. A stopped retry succeeds; the original failure remains visible and the route reports six known input tokens from one of two runs. A separate refusal after revocation exposed a missing second exception. The corrected report distinguishes the old `worker_exit` from a new `policy_denied` with no invented generation.
- Verified active descendants, delivery IDs, lost-owner reconciliation, omitted approval placeholders, missing observations, zero cost, partial output counts and old launch events without size or reuse metadata. Inspected both terminal and JSON output. Existing attempt states are read without mutating jobs or authorization. No new credentials, session IDs, message bodies or prompt content are logged.
- Initially the fixture received two copies of a question and two copies of a consultation answer. The worker now gets one copy plus a same-input reference. Equal bodies from distinct posts are retained. The tests compare exact prompt lengths per delivery and cover session resume, history recovery and thread isolation.

## Frozen comparison

Each binary ran the same five cases in fresh projects with one slot, local executables and identical results. The fixture measured the UTF-8 argument directly. The delivery used a 2,048-byte body; the consultation used a 2,048-byte payload plus a short request prefix and a 2,048-byte answer. The retry fixture wrote a file, failed, then succeeded on explicit retry. The first comparison script accidentally failed the coordinator rather than the worker; the harness was corrected before the measurements below.

| Case | Runs per build | Baseline bytes | Candidate bytes | Saved bytes |
| --- | ---: | ---: | ---: | ---: |
| Addressed question | 1 | 4,648 | 2,616 | 2,032 |
| Consultation and return | 3 | 12,547 | 8,484 | 4,063 |
| Direct assignment | 1 | 512 | 512 | 0 |
| Same assignment through coordinator | 3 | 2,339 | 2,339 | 0 |
| Delegation and retry | 4 | 2,852 | 2,852 | 0 |

The two extra coordinator turns added 1,827 bytes in this fixture. No claims about provider-token savings: short bodies can cost more to reference than to repeat, and tools and native context can dominate the provider input. Launch counts were unchanged between builds.

## Independent trial

One authorized `tester` task through a pinned Noxlet candidate and OpenCode, `niner/cx/gpt-6.2-sol`, no explicit effort, one slot and a one-run ceiling. A disposable candidate contained both read-only binaries, the fixture and the comparison script. The tester ran the comparison once, confirmed all five results and noted that sorting byte counts would miss a swap between attempts. The external coordinator tightened the check to match measured launch order against event job IDs and generations and confirmed all 12 sizes. The tester preceded the final refused-retry reporting fix; that case was verified separately with subprocesses.

No operator intervention during the model run. Observed: 31,738 ms, 1,340 prompt bytes, 22,199 reported input and 786 output tokens, no native resume. Reported cost zero is not proof of billing. Supervisor stopped; isolated worker home removed. No live multi-member rerun, Linux test or inference-cost comparison.

`just check`: formatting, Clippy, 79 control-loop and 11 project tests, and 15 strict OpenSpec validations passed. See [Reading a report](../../../docs/cli.md#reading-a-report) for interpretation.
