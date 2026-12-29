# Execution measurements and L09 · 2026-12-29

## Candidate and offline verification

`change/observe-agent-execution`, working diff at `356fe00` including CLI-first member work. External implementation; no company authoring. macOS, development schema 18, pinned controller SHA-256 `6c4850a119718a2bed489835b4f4fadcc7c2f52441b93b8a051ea672f3f0ce88`. The separate L05/L06 candidates were not integrated. L05 still applies; L06's `docs/cli.md` context names schema 17. Verified both patches in sequence in a disposable copy after refreshing only that unchanged context line for schema 18. Retain the original reviewed artifacts.

Before implementation `just --command cargo test --offline --locked --test control_loop -- traced_report trace_counts_refusals` failed twice with `invalid_usage` for `start --trace`. Later probes caught a missing aggregate step count and a zero where an observation had rolled back. Final `just check`: formatting, Clippy, 98 control-loop and 19 project tests, 35 strict OpenSpec validations passed. `python3 scripts/rehearse-company.py`: 20 acknowledged scripted launches. `baseline-17` in that script is a fixture label. The actual SQLite version is 18.

Reviewed against `REVIEW.md`: operator chooses trace at startup; member dispatch validates the live claim and intersects grants before the scoped query. An out-of-root lookup returned no attempts. Same-generation command counts included a refused read and repeated status; no extra worker or queue action. A fixture with two tools in one step retained a 13 ms read, UTF-8 output length, an unknown category and a reversed clock as unknown duration. Checked stored rows, logs and reports for fixture secrets. Three 30,000-byte prerequisites became references, not 90,000 inline bytes. A delivery was separately addressable by xID. An injected measurement failure rolled back step/command detail and left the acknowledged launch requiring reconciliation. The original state and observation transactions remain distinct.

External replay in fresh state: `RECOVER_SUMMARY`, stop, `task retry t1 --synthesis-only`, `start --trace`, stop. Four launches, one failed final result, one retry, one native resume, 7/14 inline result bytes repeated, 5,555 total prompt bytes matching ordinary accounting, 12,000-byte final result. A stopped database marked version 17 returned `unsupported_schema` and remained byte-identical. No migration. Linux, live Claude, high-load behavior and the incremental cost of collection are unmeasured.

## L09 · Matched live handoffs

**One wait passed the locked gates for these pairs.** See the [COO plan](l09/plan.md), [COO assessment](l09/results.md), [attempt counters](l09/attempts.txt) and [step counters](l09/steps.txt). The latter two are space-delimited, one header each; attempt keys are root/job/generation. Step rows use `-` for no tools and sum reported tool times and output lengths within the step. All tool events had measured outcomes, durations and output lengths. These times can overlap, include adapter work and do not measure shell CPU or model latency.

The operator used the approved subscription, OpenCode 2.5.1, a fresh isolated project `614845a0aa45…`, one slot, depth one, 3,300 s trial deadline, launch cap 30 and 300 s per launch. No product edits or new grants. COO, CPO and CTO used `niner/cx/gpt-6.3-astra#high`, researcher used `niner/cx/gpt-6.2-sol` with fresh sessions and no tools. The operator verified routes and trust, submitted the design task, checked r1 before measurement, withheld the plan and key during execution, set each root limit while stopped and launched the six comparison roots. Design had room for seven launches and used one. Each S root was capped at five, each G at four, scoring and audit at one each. `start --trace` was supplied each time. This was an externally administered comparison; there was no unplanned rescue, retry or regrading.

The operator verified exact child titles against the six frozen assignments, shuffled whole final answers with seed 2909, supplied only cases, anchors and anonymized submissions to CTO t20 (one step, no tools), then sent the sealed scores and sanitized counters to COO t21. The paired schedules and all twelve pass judgments match the [results table](l09/results.md#root-totals-and-pooled-totals). The schedule was externally specified, not spontaneously chosen. No earlier answers were supplied to the comparison roots. Same-user project tools do not enforce isolation against deliberate inspection.

| Three roots per arm | Separate waits | One wait |
| --- | ---: | ---: |
| Accepted | 6/6 | 6/6 |
| Worker ms | 144,999 | 124,927 |
| Summed root wall ms | 146,154 | 125,935 |
| Launches / steps / tools | 15 / 27 / 12 | 12 / 21 / 9 |
| Reported input / cache reads | 117,172 / 129,312 | 95,055 / 81,405 |
| Prompt / repeated result bytes | 72,706 / 4,814 | 50,335 / 0 |

The primary reduction was 13.84%, with three strict wins. The CPO saved 21,513 ms; the researchers used 1,441 ms more. Grouping preserved separate assignments and removed only the intermediate yield. Both arms together used 12 task and nine yield calls with zero refusals. Cache reads differed: one Sol launch in G reported 5,120 fewer input tokens alongside 5,120 cache reads. Do not equate reported input differences with billing. No general conclusion about dependent assignments, large teams, riskier work or human feedback time.

### Operator closeout and correction to the in-flight COO account

The preserved COO document was written before its own launch ended. The apparent component discrepancy in its last section is an arithmetic omission consistent with excluding `history` (`[]`, two bytes per launch). The operator checked all 30 component sums individually against `prompt_bytes`: **141,931** through scoring and **152,573** after the final 10,642-byte prompt. All 85 steps and 55 tool events reconciled with ordinary attempts, as did each token/cache counter. The primary comparison already used the correct prompt totals. The final COO audit took 214,430 worker ms, 71,462 input and 7,417 output tokens, 354,402 cache reads, 24 steps, 23 tools and 14 member commands. A cross-thread supersession refusal was corrected by recording a separate r2. This was the only command refusal, outside both arms.

**Whole study:** 745.41 s elapsed from design admission through final stop including gaps; 657,354 worker ms, of which 269,926 in the arms and 387,428 in design, scoring and audit. 30/30 acknowledged launches, 21 tasks done, nine native resumes, no failed workers or pending decisions. 333,907 input, 20,216 output, 675,579 cache reads and zero cache writes. 40 member commands. Supervisor stopped, zero workers and remaining trial processes. Initial files verified against the manifest accounting for operator-controlled root limits. Private state and credentials removed. Operator labor, subscription quota, monetary savings and broad adoption remain unknown or pending. A next trial would require a new grant.
