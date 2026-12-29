# Proposal verification

Working tree based on `356fe00`, branch `change/establish-autonomous-company`. Proposal and change index only.

- `openspec status --change establish-autonomous-company --json` reported all four artifact groups complete.
- `just check` passed formatting, Clippy with warnings denied, 91 control-loop tests, 19 project tests and 31 strict OpenSpec validations including this change.
- `git diff --check` reported no whitespace errors in the index update.

The checks cover the proposal and existing software. The proposed roster, company skills, bootstrap rehearsal and live evaluation have not run. No provider calls or changes to the operational team were made.

## Implementation and offline rehearsal

Working diff against `356fe001892a0098153b6181c0c5e1f79c3f54fe` on the same branch, macOS. No runtime or starter-team changes. Before migration, `target/debug/noxlet status --json` showed a stopped supervisor, no tasks, deliveries, workers or pending decisions. `config --json` had no stored member overrides. The old roster failed the new default-recipient assertion (`nox`). An isolated copy with the pre-existing local overrides rejected `developer` as unknown. Remapping `nox` → `ceo` and `developer` → `developer-1` in the copy resolved 13 members. CPO, CTO, COO, developer-2, researcher and release still need routes or a fallback. The original ignored file remains operator-owned and needs migration before using the roster in that checkout.

The governance walkthrough assigns disputed product priority to CPO, increased state risk to CTO and budget expansion to the Founder. The intake example defers a field rename pending a direct response check. These are worked examples, not live decisions.

`just --command cargo build --locked` and `python3 scripts/rehearse-company.py` passed. The script pinned the binary outside its disposable candidate, with new state, one slot and the scripted OpenCode adapter `test/fixture`. Fixture development exposed a missing skill/role copy, missing adapter step framing and cross-task session reuse; the final adapter emits a unique session per new context. The script checks direct selection of the six inactive specialists in a separate never-started queue. A wildcard probe could see company skills but not the external operator guide. The probe was removed before execution.

| Phase / actor | Evidence, assistance and disposition |
| --- | --- |
| Setup / external operator | Planned infrastructure: supplied the same synthetic `baseline-17` and explicit skills without project tools to four leads (`t1`–`t4`). Discarded the first receipt; recovered the sole completed CEO task by intent after stop, with no second launch. |
| Selection / CPO and CEO | `t5` triage, `t6` synthesis with a correlated CTO reply, `r1` recorded the alternative. CPO's attempted engineering delegation `t8` failed with `recipient_denied`; no unauthorized child ran. Route through CTO instead. |
| Delivery / CTO and developer | `t9` delegated `t10` and resumed on its result. The operator staged the known check sequence. `t11` passed behavior but `t12` blocked v1 for its incorrect label. `t13` corrected it. Fresh `t14` and `t15` rechecked v2; `t16` reported verified, not released. The harness independently checked exact file content and report. |
| Recovery / external operator | `t17` was stopped after writing an unverified partial artifact. Inspected the stopped state and file before a simulated manual correction. `t18` verified the rescue as assisted. No replay. A future improvement could supply a durable work receipt. The separate `lost_supervisor_quarantines_attempt_until_exact_confirmation` test covers unconfirmed exit, blocked admission and stale-generation refusal. |

Final fixture run: 5.488 s wall including setup and cleanup, 20 acknowledged launches (CEO 4, CPO 3, CTO 4, COO 1, developer-1 3, tester 3, reviewer 2). Failures and interruptions retained; no extra specialist runs. Provider usage and cost unknown, no model service contacted. Supervisor stopped with zero workers. Disposable state removed.

Review against `REVIEW.md`: roster and tool boundaries checked at intake and on execution; project tools remain trusted same-user execution. A successful review task can report a blocker. Dependencies alone do not gate quality. The actual advisory and acceptance judgments were scripted. `just check` reached strict validation after formatting, Clippy and both test suites passed; 31 OpenSpec items passed. `git diff --check` passed. All 38 relative document targets checked in the company, backlog, operator and change documents resolved.

## L01: authorized live leadership assessment · 2026-12-28

The Founder authorized local route migration and leadership assessment only, up to 20 model launches. Updated the ignored local profiles; `config validate --json` and `team --json` resolved all 13 identities (seven careful, six fast). No source edits. Pinned Noxlet 0.1.0, OpenCode 2.5.1, isolated candidate and home, one slot, four tool-denied leads on Astra high. The trial restricted the roster to those four, removed delegation and allowed only the required consultations. Per-root maxima: four assessments at one each, then two roots at five each, so at most 14 launches admitted. Three bounded supervision windows (360/330/310 s ceilings) took 68.2/64.3/40.1 s including start and stop. No inactive specialists ran.

| Member | Launches | Worker ms | Input / output tokens |
| --- | ---: | ---: | ---: |
| CEO | 3 | 39,756 | 22,951 / 1,311 |
| CPO | 5 | 70,470 | 31,392 / 2,138 |
| CTO | 2 | 29,165 | 14,530 / 774 |
| COO | 2 | 28,888 | 14,723 / 947 |

`report --json`, task results, threads and `decision list --json` verified 12 distinct acknowledged job/generation pairs, 12 measured steps, zero tool calls, six completed tasks, three answered consultations, four decision records, no failures or retries. Reported cost zero does not establish remaining quota or billing. Final status stopped, no workers or pending questions. Trial credentials, sessions and temporary state removed; IDs below identify observations from that trial only.

- **Planned assistance:** operator supplied one sanitized factual baseline in separate threads for independent assessments (`t1`–`t4`), staged phases and directed consultation order. Leads did not inspect the repository. CEO questioned routine CEO coordination; CPO questioned whether field naming was a product defect; CTO and COO challenged the lack of headroom for verification.
- **Advice:** the operator provided the original six handoffs, the corrected guide and the editorial comparison. CPO (`t5`) consulted CTO and COO (`x6`, `x7`), prioritized a reserve analysis (`r1`), then independent discovery (`r2`), and deferred API changes (`r3`).
- **Corrective operator intervention:** the proposed stop rule conflated a configurable per-root limit with a cross-root allowance. The operator clarified this distinction and that the previous problem had been supplied for zero worker launches. CEO (`t8`) consulted CPO (`x9`); CPO withdrew the priority in reply `m6`. CEO recorded discovery first (`r4`). This changes the practical order; `r1` was not formally superseded. The decision depended on operator context, so this is assisted planning.

### Prioritized proposals, not queued work

1. CPO: give a fresh real snapshot without naming the obstacle. One member identifies user loss, source and measurable acceptance; another verifies independently. Two launches, no operator clarification; name the missing fact if inconclusive.
2. CTO: after confirmed discovery and authorized capacity, test a shorter delivery path without routine CEO mediation, keeping independent test and review on one exact revision. COO investigates reserve pressure if a limit actually prevents acceptance. Include diagnostic costs in comparisons.
3. COO: repeat the direct versus coordinated editorial comparison on comparable new cases with blind scoring before generalizing one pair. CPO revisits `evidence`/`result` only on recurrence with accurate instructions. Defer scaling until there is demonstrated demand.

The [delivery mission](../../../skills/company-operator/MISSION.md) remains pending separate authorization. No autonomous engineering outcome, measured process gain, parallel production work, release or sustained autonomy demonstrated. The operator still initiates phases and supplies snapshots.

## L02: Autonomous Product Discovery

2026-12-29 · Founder authorized discovery only, up to 30 worker launches. Pinned Noxlet 0.1.0 at the L01 working base, OpenCode 2.5.1, private disposable project `4113f27be3ec…`, one slot. Six-member trial roster: CPO could delegate to UX, onboarding and researcher, and consult CTO and COO. Unlike the checkout, researcher had project tools for this trial. Only those three specialists had tools; they received public documentation, product files, a compiled candidate and independent scratch areas for nested local fixture checks. No proposed solutions or L01 recommendations were supplied. Preflight corrected the scratch home location before live admission. The operator verified all 66 non-scratch inputs unchanged.

### Result and priorities

CPO selected an instruction experiment over an immediate product change (`t8`, `th2`, `r1`). The operator persisted the ranked outcomes in English:

1. [Reliable delegation](../../../.noxlet/backlog/reliable-delegation.md) — COO, matched short-title experiment, pending.
2. [Recoverable worker results](../../../.noxlet/backlog/recoverable-worker-results.md) — CTO, distinguish validation causes without storing rejected text.
3. [Find the original result after a decision](../../../.noxlet/backlog/find-result-after-decision.md) — CPO, deferred until a user benefit is measurable.

### Trace and outside help

- `t1` CPO chose the specialist questions. `t2` researcher observed correlated consultation and delegation; a fixture ignoring free text was not evidence of broken transport. `t3` UX found the answer-to-result gap for a direct approval. `t1` generation 3 failed `invalid_title` before the next child was created. **Rescue 1:** operator inspected committed work, passed `t2,t3` as prerequisites to `t4` and stated the short single-line title constraint. Accepted child titles were 1,442, 1,811 and 396 bytes respectively; the rejected title is unknown.
- `t5` onboarding verified stopped-message recovery without duplicate work and found the result gap for a delegated question. CTO `x6` suggested a human-only next command and warned against promising completion. COO `x7` preferred addressing a real operator rescue over extra navigation. `t4` generation 4 failed `payload_evidence`; its decision was not recorded. **Rescue 2:** operator attached `t2,t3,t5` to a new brief in the existing `th2` with tools denied and a concise output request. `t8` produced the disposition and one recorded decision. No repeated specialist launches. This was assisted discovery.
- **Independent check:** in two fresh projects using `test/fixture`, `task --to editor --require-approval review` after an unrelated task, then `decision answer d1 approve`, and separately the example team's `task WAIT_REVIEW` then `decision answer d1 alpha`, both printed only `Resolved d1.`. `decision show d1` identified `t2` in both. The latter required `task show t2` → `Parent: t1` → `task show t1` to see `Review incorporated`. Both finished correctly.
- **Boundary check:** an isolated scripted worker delegated titles of 1,024 and 1,025 copies of Cyrillic `Я`: accepted then `invalid_title`. Evidence of 4,096 and 4,097 copies: accepted then `payload_evidence`. These demonstrate byte boundaries, not the cause of the two live failures. Other rejected cases include controls or blank text; no rejected content was retained.
- **Cleanup intervention:** all remaining nested databases showed stopped supervisors. An orphaned interactive `expect` / `noxlet setup` from the onboarding probe was still waiting despite reported PTY cleanup. The operator terminated that owned setup, confirmed no trial processes remained and removed private state, credentials and transcripts. Include client processes in future shutdown checks.

### Accounting

`report --json`, task and thread inspection, `decision list --json` and `status --json` showed 13 distinct acknowledged attempts (including two failures), four completed tasks, two completed consultations, zero pending decisions and zero active workers after stop. Root limit 15; new roots admitted only after prior work was terminal, with 30, 25 and 18 launches remaining. The three supervised windows took 266.2, 330.1 and 14.5 seconds, excluding operator work. Nested fixture runs used no models.

| Member | Route | Launches | Worker ms | Input / output tokens |
| --- | --- | ---: | ---: | ---: |
| CPO | Astra high | 8 | 118,661 | 52,997 / 3,547 |
| Researcher | Sol | 1 | 123,024 | 75,176 / 3,841 |
| UX | Astra high | 1 | 102,841 | 49,799 / 3,100 |
| Onboarding | Sol | 1 | 233,259 | 94,009 / 7,493 |
| CTO | Astra high | 1 | 12,540 | 6,942 / 354 |
| COO | Astra high | 1 | 13,461 | 7,299 / 357 |

78 adapter steps, 65 tool events, 286,222 input and 18,692 output tokens. Launches are not provider requests. Subscription capacity and billing remain unknown. No source changes, live instruction comparison, autonomous delivery or release.

## L03: Self-improvement · 2026-12-29

**Decision `r4`, COO (`t26`): defer adoption.** The concise result instruction met the observed gate. Repeat it against fresh controls before changing the operational team. The first delegation instruction failed the gate. A revised word target worked on the same inputs but was exploratory. This is a pilot on three deliberately demanding Russian briefs, not an estimate of the production failure rate.

### Setup and interventions

Founder authorized up to 30 worker launches and instruction experiments in a disposable copy. Base `356fe00` plus company working diff, original `cpo.md` SHA-256 `ec8fcaf89073ab9e77a7e69ed0d8c3ca2e6a33f6824ca1514637a3d8d537ffdb`. Pinned Noxlet 0.1.0, OpenCode 2.5.1, private project `56be0b8f…`. No tools, one slot, new per-task contexts; CPO could delegate only to researcher. One root at a time, max three launches for handoffs and one otherwise, bounded supervision windows of 260 and 180 seconds respectively. Counted actual launches before admitting each root.

COO designed the comparison (`t1`). Operator preflight caught a nonexistent task body and then a switch to English in the first two drafts. COO corrected both (`t2`, `t3`) before measurement. The operator staged identical briefs within each pair, appended one COO-provided suffix at a time to the isolated CPO role while stopped, and collected results. No retry, rescue or edit inside a measured arm. A later operator submission of 8,527 bytes for the second review was refused before queuing. Verified no new task or launch; shortened the review wrapper to 8,094 bytes retaining the cases and titles. This was operator assistance, not a measured worker failure.

### Comparison

Cases: (1) compare two event announcements against approved facts, distinguish false promises from unsupported parking and check the registration deadline and address; (2) compare two sequences against six launches including reserve and a possible new review; (3) separate finding a result from finding it unaided with missing observations. Handoffs required one researcher assignment and a linked CPO conclusion. Standalone synthesis required one recorded choice, rationale, dissent, before/after check and reconsideration condition, keeping the other cases separate as supporting material. Within each set, first-arm order was drawn then alternated: base first, candidate first, base first. Gate per change: three first-pass completions without help or duplication, fewer than three controls, and independent quality acceptance.

| CPO role | Roots in case order | Accepted | Launches | Sum of supervised seconds | Worker ms | Accepted bytes in case order |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| Base delegation | t4, t8, t9 | 0/3 | 3 | 33.7 | 31,331 | — |
| TITLE | t5, t7, t10 | 1/3 | 5 | 53.6 | 51,806 | child title 1,915; two refused |
| Base synthesis | t11, t14, t15 | 0/3 | 3 | 142.6 | 140,783 | — |
| RESULT | t12, t13, t16 | 3/3 | 3 | 78.9 | 77,540 | evidence 4,521 / 5,858 / 5,469 |
| TITLE2, exploratory | t19, t21, t23 | 3/3 | 9 | 114.9 | 112,388 | child titles 1,277 / 1,327 / 1,273 |

**Candidate text (tested only, not active):**

- TITLE: When delegating, return only a JSON object with status set to "delegate", to naming the recipient, and title containing the complete delegation brief. Use the user-requested language for both the brief and the child title. Explicitly include evidence, scope, constraints, and acceptance criteria in the title. Use a single nonblank line of at most 2048 UTF-8 bytes, with no control characters or placeholders. Do not include a separate task body.
- RESULT: Write final evidence as one concise, nonblank line within 8192 UTF-8 bytes, without control characters, preserving all required content.
- TITLE2 (`t18`): When delegating, return only a JSON object with status set to "delegate", to naming the recipient, and title containing the complete brief in the user-requested language. Aim for 70–100 Russian words in plain language. Compress wording, not requirements: retain evidence, scope, all constraints and acceptance criteria. Use one nonblank line of at most 2048 UTF-8 bytes, without control characters or placeholders. Do not include a separate task body.

Five `invalid_title` and three `payload_evidence` failures. Rejected content was unavailable: neither the exact validation cause nor comparable quality of rejected answers is known. Every admitted handoff had exactly one child and a resumed parent. Each accepted synthesis recorded one decision (`r1`–`r3`). Fresh reviews `t17` and `t25` saw delivered texts without arm labels and passed all delivered cases. The reviewer noted unnecessary secondary detail and an unsupported attribution of CPO authority in `t22`. TITLE2 reused controls after seeing the primary results and changed several phrases. Do not attribute the outcome solely to word count. Faster rejected handoffs did not deliver useful work.

### Accounting and next action

`report --json`, task receipts, `decision list --json` and `status --json` reconciled 30/30 unique acknowledged root/job/generation tuples: 23 measured launches and seven support launches (three design, two review, one interim, one verdict). This resolves the one-launch uncertainty in the COO summary. Astra high: CPO 19, COO 5, reviewer 2. Sol: researcher 4. 18 completed tasks, eight failed; 30 steps, zero tools, 210,363 input and 19,663 output tokens. Summed supervision windows 534.4 s, summed worker time 519,776 ms. Billing and remaining subscription quota unknown. Supervisor stopped with zero workers or pending questions. Restored the base role and removed the private trial state. No operational instruction, runtime or permission change.

If separately authorized, repeat RESULT on three new matched Russian summaries with the same independent rubric. Test TITLE2 on fresh handoffs separately. See [delegation](../../../.noxlet/backlog/reliable-delegation.md) and [result recovery](../../../.noxlet/backlog/recoverable-worker-results.md).

## L07: Autonomous Company Optimization · 2026-12-29

**CEO rejected adoption.** After [L04](../unify-member-interactions/evidence.md#l04-autonomous-product-discovery--2026-12-29), [L05](../show-task-prerequisites/evidence.md) and [L06](../show-queued-deliveries/evidence.md), the operator assigned one objective to CEO: diagnose company costs and compare a self-selected improvement under a common quality standard. CEO chose separate versus paired CPO answers to eight synthetic operator tickets. See the [company report](../../../.noxlet/backlog/l07/README.md), [frozen plan](../../../.noxlet/backlog/l07/plan.md) and [scoring key](../../../.noxlet/backlog/l07/rubric.md). No operator handoff, corrective intervention, retry or failed launch. No adoption, runtime change or new authority.

**Operator audit.** `decision list`, `log`, `task show` and `report` confirmed that r1 preceded the first measured task, all four input digests matched, and t5–t16 used the prescribed briefs and completed in order on one slot. All twelve responses and CTO scoring t17 had one step, no session resumption and zero tool events. Replaying the seeded shuffle matched the ticket order and all 16 answers in the scoring packet. CTO locked V02 and V09 as critical before COO t18 and r2. Both pointed to child t14 rather than the intended parent t9. The task wording admits some ambiguity; neither the shared miss nor 7/8 in both arms establishes a batching effect on quality.

Independent sums: separate 36,868 ms and 80,531 input tokens; paired 23,088 ms and 40,471 input tokens. Four paired time wins, 37.38% less worker time per accepted answer, but neither met the locked 8/8 gate. The 10.49% figure in the report is a partial shared-cost allocation, not measured end-to-end savings. The 12 response launches used 59.956 s; all other work including design, scoring, audit and closure used 521.407 s. CEO accounted for 445.796 s (76.7% of all worker time), including the final 107.921 s unavailable in the team's report. This is experiment overhead, not a production estimate.

**Independent fixture.** On the L05+L06 baseline, `WAIT_REVIEW` led to d1 on child t2. Answering `alpha` while stopped left t2 queued and t1 blocked. After restart and completion, `task show t2` returned `checked` with parent t1; `task show t1` returned `Review incorporated`. The operator corrected a probe assumption that a root must serialize an explicit null parent, then inspected the same stopped state. Four fixture attempts. This verifies why the target matters, not how a human would interpret the synthetic ticket.

**Controls and closeout.** macOS, OpenCode 2.5.1, Astra high (`niner/cx/gpt-6.3-astra#high`), isolated project `b37c034313b0…`, fresh state, pinned controller `b51c52ef8a898d38f13a85c16ddf3cc429a7baeae406692b7b458ffef30d7101`, temporary HEAD `2dfafa130aef46b0c770f2f2abe523530f32b4d2`, depth two, 3,300 s deadline. Operator prepared the copy with both candidate patches, ran the 20-launch scripted rehearsal, verified routes and issued `t1` on `th1` with `strategic-planning`. Only the five study files were added, copied byte-for-byte after inspection. `just check` on that copy passed format, Clippy, 97 control-loop and 19 project tests and 34 strict OpenSpec validations.

| Member | Launches | Worker ms | Input / output tokens |
| --- | ---: | ---: | ---: |
| CEO | 6 | 445,796 | 236,134 / 11,900 |
| CPO | 13 | 68,283 | 130,016 / 1,491 |
| CTO | 2 | 20,095 | 21,335 / 646 |
| COO | 2 | 47,189 | 36,257 / 1,119 |

Final totals: 23/30 unique acknowledged launches, 15 tasks and three deliveries completed, two decisions, 585.2 s elapsed, 581,363 worker ms, 103 steps, 80 tool calls, 423,742 input and 15,156 output tokens. Billing and remaining subscription quota unknown. Supervisor stopped with no workers, pending questions or trial processes. Private state removed.

## L08: Company observability and efficiency audit · 2026-12-29

External audit, no model launches. macOS, working diff at `356fe00`, schema 17, CLI-first controller SHA-256 `b51c52ef8a898d38f13a85c16ddf3cc429a7baeae406692b7b458ffef30d7101` built with `just --command cargo build --locked --offline`. L05 and L06 product patches are separate. Historical inputs were retained trial summaries and operator counters, not private sessions. Offline probes used isolated temporary directories, fresh state, the compiled CLI and `tests/fixtures/worker.sh` (`test/fixture`) only. All supervisors stopped and scratch state removed. Synthetic adapter counters are not model measurements.

### Historical baseline

| Trial | Launches | Finished steps | Tool events | Steps per launch | Summed worker s |
| --- | ---: | ---: | ---: | ---: | ---: |
| [L04](../unify-member-interactions/evidence.md#l04-autonomous-product-discovery--2026-12-29) | 7 | 167 | 160 | 23.86 | 867.230 |
| [L05](../show-task-prerequisites/evidence.md#external-operator-verification--2026-12-29) | 12 | 181 | 169 | 15.08 | 854.818 |
| [L06](../show-queued-deliveries/evidence.md#external-operator-verification--2026-12-29) | 30 | 542 | 512 | 18.07 | 2,382.164 |
| [L07](../../../.noxlet/backlog/l07/README.md) | 23 | 103 | 80 | 4.48 | 581.363 |

In each total, steps equal launches plus tool events. This is an observation, not an invariant: a step can include multiple tools. L06 leaders accounted for 370 of 512 events (CEO 62, CPO 91, CTO 174, COO 43), including hands-on discovery and verification. L07's final CEO launch alone took 107.921 s versus 59.956 s across the twelve measured response launches. It included inspection, recording and synthesis. No retained counters can split that time between those activities. The [earlier adapter comparison](../measure-adapter-overhead/evidence.md#interpretation) also found that direct replay of a Noxlet prompt matched the wrapped input count, while a native file read added a second step. It used another version and is not an estimate of current model costs.

### Controlled checks

1. **Same six assignments, different waits.** Copy the repository roster, role and skill files, one slot. Use the `CAPTURE_HANG` fixture with a CEO `strategic-planning` assignment and a 2,048-byte ASCII body. Drive the active member CLI as in `tests/collaboration/mod.rs`. Create six separate keyed CPO children. Compare yielding after each child with one `yield --after` covering all six. Pause admission between fixture handoffs to release only the intended worker. Each child returns a distinct 4,096-byte body via `complete --stdin`. Inspect the first child again at the end. Require identical task results. Split fixture captures at member boundaries, not at embedded newlines; compare actual UTF-8 argument lengths to `report --json` by job and generation.

   | Measurement | Six waits | One wait |
   | --- | ---: | ---: |
   | Launches, including six CPO tasks | 13 | 8 |
   | CEO native resumes requested | 6 | 1 |
   | CEO prompt bytes | 131,819 | 37,644 |
   | Of which child result text | 86,016 | 24,576 |
   | All launch prompt bytes | 151,313 | 57,138 |

   Sequential CEO arguments were 6,200 → 10,429 → 14,632 → 18,835 → 23,038 → 27,241 → 31,444 bytes. One wait kept the same first and last sizes. Of 94,175 bytes saved, 61,440 came from 15 repeated result bodies. With short `checked` results the totals were 65,366 versus 32,526 bytes. This tests scheduling of independent assignments, **not** L07's two tickets per model context. It establishes a byte and launch difference only. It cannot establish the quality of a live synthesis, time saved, cache reuse or billing. Do not combine work that requires intervening judgment.

2. **Moving bytes out of the prompt.** One wait over three children returning 30,000 bytes each reduced the resumed CEO prompt to 6,688 bytes because all three results became references. Fetching each `task show` returned 30,172 bytes, or 90,516 bytes of member CLI output outside `prompt_bytes`. This measures stdout, not how much an adapter would forward. In the 4 KiB serial case the harness made 32 authenticated CLI calls but the fixture emitted zero `tool_use` events. These are separate boundaries.

3. **Budget lookup.** With 30 previous independent roots, a project-inspecting lead in the 31st root received 27,834 bytes from member `report` (31 attempts and request summaries), 4,395 from `task list`, 461 from `whoami` and 201 from `status`, including the trailing newline. Both status and report returned the same 19 unreserved launches. A restricted observer in the next root saw only one attempt and one request in its 1,649-byte report. Prefer `status` for launch headroom, `whoami` for permissions and `report` for actual accounting. These are CLI output sizes, not token savings. No evidence that L06 leaders used reports unnecessarily.

4. **Coverage and failure.** `METERED` emits step inputs 12 and 6, outputs 3 and 2, cache reads 7 and 11 and one read event. The report retained 18 input, 5 output, 18 cache reads, two steps and one tool event, not the per-step split or tool identity. `METERED_PARTIAL` kept input/output and lost both cache totals. `METERED_BAD_EXIT` kept the complete counters on `worker_exit`; `BROKEN` yielded `invalid_output` and unknown usage. No fixture tool input appeared in report or log. The 31-launch observer total was unknown for input, with 216 known from 30 launches. Setup probes corrected a multiline capture split and too-short fixture waits before counting completed cases. Fixture timing is excluded. `just check` on the audited working tree passed formatting, Clippy, 95 control-loop tests, 19 project tests and 34 strict OpenSpec validations.

### Where attribution stops

- [Claim construction](../../../src/jobs.rs#L165) selects up to eight recent terminal children, 32 receipts and bounded [history](../../../src/conversation.rs#L194). [Prompt assembly](../../../src/worker.rs#L227) includes the instruction, role, guide and applicable context even with a native session. Above 85,000 serialized input bytes, child and prerequisite results over 1,024 bytes become references for channel-enabled members. The final prompt limit is 126,000 bytes. A native resume flag says only that a session ID was supplied.
- [Observation](../../../src/worker.rs#L394) sums completed step counters and counts tool events. Invalid or interrupted streams can lose counters. [Supervisor timing](../../../src/supervisor.rs#L432) spans session lookup through observation and acquisition of the measurement transaction, including process and polling overhead; it excludes queue time and final job commit. [Storage](../../../src/store.rs#L367) reconstructs attempts, not step timelines. The event sequence orders records but has no timestamp. A tool event is neither proof of success nor one Noxlet operation.
- [Member dispatch](../../../src/member.rs#L185) loads attempts before filtering by scope. Inspection reads return before write receipts. A project-visible report therefore scales with project history even when only the current budget matters. The [channel](../../../src/collaboration.rs#L86) has a 1 MiB frame limit. No frame refusal was observed in the probe.

**Next measurement, not an implementation:** In a separate change, correlate opt-in counters by root, job and generation. Count post-compaction prompt bytes by component and repeated result IDs; member operation counts, response bytes, failures and durations by operation; adapter step ordinals, available token/cache deltas and tool categories. Measure wall and worker time separately. Keep missing values unknown, retain no raw prompts, arguments, file names, tool output, session IDs or reasoning, and avoid putting detailed traces into the default member report. Validate with the same fixtures, then compare matched independent handoffs under identical quality checks before changing defaults.
