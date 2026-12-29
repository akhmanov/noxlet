# L09 — One wait for two independent assignments

**Decision r2 adjudicates r1: recommend G for two ready, independent assignments on one slot.** Both schedules earned 6/6 blind passes. G used 13.84% less worker time per accepted answer and won all three matched blocks. All frozen comparison gates passed. This is a recommendation, not authorization to change practice. The 30-launch study is full; wait before any further work. Adoption outside this comparison remains pending.

## Comparison and acceptance

Only the wait schedule changed. S waited after each assignment; G submitted both separately before waiting once. Each root used a fresh CPO and two fresh text-only researcher contexts. The controller checked all 12 assignment titles verbatim. Order was S–G, G–S, S–G. Work ran serially. The measured coordinators used only task and yield. No exposure was observed; shared user access was not a security boundary.

The operator shuffled whole outputs. CTO scored once, in one step without tools, timing or mapping, before unblinding. The same attribution, correctness, units and reasoning standard applied to every answer. Both versions passed both cases in each block: A distinguished confirmed launches and partial usage from unknowns; B separated elapsed from worker time and repeated bytes from billing; C rejected both an over-budget start and a misleading aggregate saving. No missing or misattributed results, critical errors or regrades (12/12 judgments).

### Root totals and pooled totals

Times in ms. Worker includes all coordinator and researcher runs. Wall is submission to first observed terminal outcome (observation interval at most 200 ms plus CLI overhead); pooled wall sums separate root windows. Queue sums launch waits, which can overlap other runs. It is not additive to worker time.

| Block/arm | Root | Blind ID | Passes | Launches | Resumes | CPO | Researcher | Worker | Wall | Queue |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A S | t2 | V2 | 2/2 | 5 | 2 | 28,855 | 19,543 | 48,398 | 48,747 | 9,118 |
| A G | t5 | V5 | 2/2 | 4 | 1 | 23,861 | 18,229 | 42,090 | 42,608 | 27,542 |
| B S | t11 | V4 | 2/2 | 5 | 2 | 31,081 | 18,633 | 49,714 | 50,132 | 11,215 |
| B G | t8 | V3 | 2/2 | 4 | 1 | 22,190 | 20,509 | 42,699 | 42,923 | 23,591 |
| C S | t14 | V1 | 2/2 | 5 | 2 | 28,173 | 18,714 | 46,887 | 47,275 | 10,944 |
| C G | t17 | V6 | 2/2 | 4 | 1 | 20,545 | 19,593 | 40,138 | 40,404 | 25,485 |
| **S** | 3 | | **6/6** | **15** | **6** | **88,109** | **56,890** | **144,999** | **146,154** | **31,277** |
| **G** | 3 | | **6/6** | **12** | **3** | **66,596** | **58,331** | **124,927** | **125,935** | **76,618** |

Input, output and cache reads are separate token counters. Inline result bytes are within prompt bytes; repeated bytes count only later appearances of results within a root. Commands are calls, checked separately for failures.

| Root/arm | Input | Output | Cache read | Prompt B | Inline B | Repeated B | Steps | Tools | Commands | Shell output B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| t2 S | 39,047 | 1,242 | 43,180 | 23,863 | 4,790 | 1,592 | 9 | 4 | 4 | 216 |
| t5 G | 33,335 | 1,134 | 25,448 | 16,333 | 3,045 | 0 | 7 | 3 | 3 | 161 |
| t11 S | 38,995 | 1,213 | 42,961 | 24,303 | 4,912 | 1,483 | 9 | 4 | 4 | 224 |
| t8 G | 33,441 | 1,245 | 25,437 | 17,127 | 3,601 | 0 | 7 | 3 | 3 | 163 |
| t14 S | 39,130 | 1,229 | 43,171 | 24,540 | 5,171 | 1,739 | 9 | 4 | 4 | 224 |
| t17 G | 28,279 | 1,229 | 30,520 | 16,875 | 3,368 | 0 | 7 | 3 | 3 | 168 |
| **S** | **117,172** | **3,684** | **129,312** | **72,706** | **14,873** | **4,814** | **27** | **12** | **12** | **664** |
| **G** | **95,055** | **3,608** | **81,405** | **50,335** | **10,014** | **0** | **21** | **9** | **9** | **492** |

Coverage applies to every comparison field: launch counters and traces 5/5 per S root and 4/4 per G root (15/15 and 12/12); wall and intervention records 3/3 roots per arm; quality 2/2 per root. Each root finished at its exact cap. For **each** root: zero uncertain starts, queued-only jobs, advice launches, retries, failed launches, failed answers, rework, rescues, unplanned interventions, command failures/refusals, reference fetches and cache writes. The nine blocked coordinator generations were scheduled yields, not failed work. Counted each acknowledged (root, job, generation) once, including all nine subsequent resumes. The external operator retains attempt-level records.

### Frozen rates and decision tests

Divide each total by that row's blind passes. Pool totals before dividing; reductions use `100 × (1 − G/S)` on unrounded rates.

| Block/arm | Worker ms/pass | Wall ms/pass | Input/pass | Prompt B/pass | Launches/pass |
| --- | ---: | ---: | ---: | ---: | ---: |
| A S | 24,199 | 24,373.50 | 19,523.50 | 11,931.50 | 2.50 |
| A G | 21,045 | 21,304 | 16,667.50 | 8,166.50 | 2.00 |
| B S | 24,857 | 25,066 | 19,497.50 | 12,151.50 | 2.50 |
| B G | 21,349.50 | 21,461.50 | 16,720.50 | 8,563.50 | 2.00 |
| C S | 23,443.50 | 23,637.50 | 19,565 | 12,270 | 2.50 |
| C G | 20,069 | 20,202 | 14,139.50 | 8,437.50 | 2.00 |
| **S pooled** | **24,166.50** | **24,359** | **19,528.67** | **12,117.67** | **2.50** |
| **G pooled** | **20,821.17** | **20,989.17** | **15,842.50** | **8,389.17** | **2.00** |
| **Reduction** | **13.84%** | **13.83%** | **18.88%** | **30.77%** | **20.00%** |

| G minus S | Worker ms/pass | Worker reduction | Root wall ms | Input tokens | Prompt B | Repeated B | Launches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A | −3,154 | 13.03% | −6,139 | −5,712 | −7,530 | −1,592 | −1 |
| B | −3,507.50 | 14.11% | −7,209 | −5,554 | −7,176 | −1,483 | −1 |
| C | −3,374.50 | 14.39% | −6,871 | −10,851 | −7,665 | −1,739 | −1 |
| Pooled | −3,345.33 | 13.84% | −20,219 | −22,117 | −22,371 | −4,814 | −3 |

The primary reduction exceeds 10% with 3/3 strict wins (required 2/3). Input fell, prompt and repeated bytes strictly fell, and wall/pass was 86.17% of S (ceiling 110%). Quality, schedule integrity and required coverage all passed. The unknown audit tail is outside both arms.

## What constrained delivery?

The first avoidable delay was restarting the coordinator before issuing an already specified second task. The assumption that every first answer needs review before the next assignment did not hold here. CPO saved 21,513 worker ms; researcher time **rose** 1,441 ms, leaving 20,072 ms saved. CPO input fell from 72,529 to 55,532 tokens. Researcher prompts were identical in size (5,415 B per arm); the 5,120-token researcher input difference coincided with 5,120 cache reads in G's C block. Even the coordinator alone showed lower input. Cache behavior limits attribution.

All 22,371 fewer prompt bytes were coordinator-side, but only 4,814 (21.5%) were identified repeated results. Removing a resume also removed other context and one yield per root. The test cannot assign the time saving to replay alone. Earlier submission increased summed queue time by 45,341 ms while wall fell; waiting jobs shared the same clock with active work. More slots were neither needed nor tested.

Dependencies ranked by consequence and exposure:

1. **Room for independent acceptance.** One missing judgment out of twelve or loss of the single blind handoff defeats adoption. Six manual submissions and one transfer were planned; no spare launch remained for recovery.
2. **Independence and attribution.** All six roots required correctly matched pairs. G removed three intermediate reviews. If answer one can redirect task two, the lost checkpoint can cost more than the saved launch. First-feedback latency was not measured.
3. **Coordinator overhead.** Six S resumes versus three G. Unchanged repeated bytes under full tracing would contradict the replay mechanism. If coordinator savings disappear or extra researcher, synthesis or verification work consumes them on comparable pairs, the restart is no longer the practical bottleneck. A quality loss defeats the recommendation even if time falls.

Three short synthetic pairs, uneven order balance, variable cache/model behavior and one assessor support a narrow operational choice, not a significance claim. Production pair frequency, operator time saved, billing effects and accepted work per subscription allowance remain unknown.

## Study accounting outside the comparison

The member efficiency report shows 30 acknowledged and traced launches, 29 with completed worker counters. Design 1 + S 15 + G 12 + scoring 1 + audit 1 = **30/30**, no uncertain starts. The 27 comparison launches sum to 269,926 worker ms and 272,089 ms of root windows. The separate phases below do not enter either rate.

| Phase | Worker ms | Observed window ms | Queue ms | Input / output | Cache read / write | Prompt B | Steps / tools / commands | Shell output B |
| --- | ---: | ---: | ---: | --- | --- | ---: | --- | ---: |
| Design t1 | 153,597 | 155,640 including stop | 964 | 40,359 / 4,695 | 110,460 / 0 | 6,359 | 12 / 11 / 5 | 4,754 |
| Blind scoring t20 | 19,401 | 19,620 | 144 | 9,859 / 812 | 0 / 0 | 12,531 | 1 / 0 / 0 | 0 |
| Audit t21 in progress | unknown | unknown | 146 | unknown | unknown | 10,640 components only | unknown | unknown |

Each completed outside row has 1/1 coverage; audit launch, queue and prompt trace 1/1, full prompt size, final timing, usage and activity 0/1. All three have zero resumes, inline/repeated bytes and references. Through scoring (29/30 launches): 442,924 worker ms, 262,445 input, 12,799 output, 321,177 cache reads, zero writes, 61 steps, 32 tools, 26 commands, 5,910 shell output bytes and no command failures. Project queue 109,149 ms and inline/repeated bytes 24,887/4,814 cover 30/30. The CLI prompt components sum to 152,513 B across 30 launches. Excluding audit, that is 141,873 B versus 141,931 B in the supplied full prompt counters. The comparison uses full sizes consistently; no component or result body was added twice.

The independent clock reached **530.46 s at audit admission**. About 83.11 s lie outside the listed pre-audit windows; that residual is not a labor measurement. Planned operator work comprised setup, six fixed submissions, one blind shuffle and transfer, and one audit handoff. Separate labor and phase durations were not supplied. No corrective operator handoff. During audit, one cross-discussion supersession was refused; the adjudication was recorded separately as r2 in the same launch. This was an audit-only command correction, not an arm retry or a new launch. Final elapsed, audit totals and operator labor await external close.

## Reusable procedure and advice

1. Confirm that both assignments are ready, independently answerable, separately labeled and safe to issue without first feedback. Otherwise keep S, especially for ambiguous or high-consequence work.
2. Reserve the full path through verification and close against both local and global limits. Count uncertain starts separately. If authorized and covered, issue two separate keyed tasks in order, yield once for both receipts and end the launch. On resume, match both results to their labels and preserve qualifications.
3. Require the same independent rubric and complete comparison counters. Revert to S on quality loss or harmful intervention. Retain S on missed cost gates; keep an incomplete comparison open. Do not equate fewer launches with extra allowance.

COO owns this assessment. CTO provided scoring only. No consultations were authorized. Before wider use, obtain CTO verification and workspace capacity, CPO demand for genuinely ready pairs, and CEO allocation advice. Refer reserved choices through CEO to the Founder. Ask the operator to confirm the next ceiling, remaining subscription allowance, provider limits and reset/time window including mandatory checks. **Wait:** zero launches remain here, and external headroom is unknown.
