# Measuring adapter overhead · 2026-12-28

## Method

macOS, frozen Noxlet `0c80ba0`, OpenCode 2.5.1, `niner/cx/gpt-6.2-sol` without an explicit variant. A disposable project had one slot, a three-run limit per root and maximum delegation depth one. An external counter capped all comparisons together at 18 `opencode run` launches, excluding capability probes. The worker home was isolated from the operator's agents and skills. Only the authorized route was provisioned. The direct controls used the same worker home, executable, path, model and standalone JSON mode as Noxlet.

A temporary forwarding executable counted UTF-8 bytes of the actual prompt and observed `step_finish` counters, tool events, session selection and process duration. It forwarded the original stream to the controller. No tool output, session identifiers or credentials are part of these results. The offline rehearsal used a synthetic executable and passed all 18 launches, including model selection, replay equality, session reuse and result checks. Synthetic token counters are excluded.

### Reproduction recipe

1. Use a disposable project and the [isolated worker setup](../../../docs/cli.md#worker-route). Do not use the operator's normal project or credentials by default. Start from a tool-denied `worker` with instructions `Do only the stated calculation. Use no tools unless explicitly asked. Never delegate unless instructed.` Run `task --to worker "Find the total of 18 and 19. Evidence must be the number alone."` Expect exactly `37` in the completed result. Start and stop the supervisor around each case. Use separate task IDs and threads.
2. In the restricted directory compare the same assignment through direct `opencode run --standalone --format json --model <route>` with `Use no tools. Return exactly one JSON object with status completed and evidence as a string.` appended, then replay the controller's original prompt byte for byte as a new session. Check the returned status and evidence independently. Use the same exact wrapped prompt for two direct runs in the project directory, changing only the project policy between snapshots disabled and snapshots disabled plus a global `tool.use` denial. Neither prompt asks for a tool.
3. Use a project-enabled worker under a trusted profile. Compare the plain project, a synthetic `AGENTS.md`, one offered `.noxlet/skills/brief` entry, and `--skill brief`. The project file and skill body use the same 1,737 bytes: `Use plain, precise answers. Follow the requested response format.` followed by 30 numbered lines `Example N: an item marked complete needs no follow-up.` The skill description is `Check concise answers and enforce the requested response format.` Remove the project file before the skill cases. Remove the skill selection before asking for one read of `numbers.txt` containing `18 19` and a newline. Require the same sum and one tool invocation.
4. With project tools denied, run two tasks with `session: persistent`, then one with `session: fresh`. Use identical titles and verify actual session selection. For the two-stage case use `Take the number returned by the worker, multiply it by two and put only the number in evidence.` First let `lead` delegate the original addition to `worker` and resume. Then assign the addition to `worker` and enqueue `check` with `--after <worker-task>`. Require `37` from the worker and `74` from the final recipient in each path. The lead has an explicit instruction to delegate; the dependent checker receives the prerequisite result instead.

The experiment is a single sequence, not a randomized latency or billing study. Use the [OpenCode CLI](https://opencode.ai/docs/cli), [configuration](https://opencode.ai/docs/config) and [instruction discovery](https://opencode.ai/docs/instructions) references for the native controls. A different installation, cache history, project root or tool catalog may change the result.

## Live observations

One sample per row. `Input`, `Output` and `Cache read` are separate `step_finish` counters summed over the indicated launches. Every measured cache-write and cost field was zero; the latter does not establish a zero bill. Seconds are summed adapter process time, not supervisor startup or end-to-end time. The wrapper did not change model or effort. The two independent paths below used the same Sol route throughout.

| Case | Launches | Prompt bytes | Input | Output | Cache read | Seconds | Result |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Noxlet, restricted | 1 | 677 | 12,219 | 14 | 0 | 2.57 | 37 |
| Direct, minimal | 1 | 156 | 12,108 | 14 | 0 | 2.21 | 37 |
| Direct, identical replay | 1 | 677 | 12,219 | 14 | 0 | 2.47 | 37 |
| Direct, project tools available | 1 | 677 | 11,593 | 14 | 0 | 2.55 | 37 |
| Direct, same directory with tool denial | 1 | 677 | 11,593 | 14 | 0 | 2.98 | 37 |
| Noxlet, project tools idle | 1 | 663 | 11,589 | 14 | 0 | 2.22 | 37 |
| Project instructions | 1 | 663 | 12,024 | 41 | 0 | 2.98 | 37 |
| Skill catalog, one entry | 1 | 1,004 | 11,659 | 14 | 0 | 2.93 | 37 |
| Explicit skill | 1 | 2,500 | 9,966 | 14 | 2,048 | 2.27 | **failed: invalid_payload** |
| One file read, two steps | 1 | 726 | 13,650 | 57 | 9,599 | 5.27 | 37 |
| Persistent, first task | 1 | 677 | 10,172 | 14 | 2,048 | 2.46 | 37 |
| Persistent, same native session | 1 | 677 | 2,169 | 14 | 10,217 | 2.52 | 37 |
| Delegate and resume | 3 | 2,848 | 26,811 | 61 | 10,296 | 8.05 | 37 → 74 |
| Explicit prerequisite | 2 | 1,429 | 14,730 | 28 | 9,728 | 4.77 | 37 → 74 |

### Interruption and coverage

The explicit skill case returned a successful process exit but did not satisfy Noxlet's payload contract. The response was not retained, so the precise cause is unknown. This is not evidence that the skill caused the failure. No retry or successful comparison is claimed for activation. The next case was interrupted because the harness tested the cumulative project failure count instead of the current run. No completed measurement was available for that launch. The operator corrected the harness to wait for active jobs, rehearsed the remaining cases offline, and used a new isolated home with a cap of eight further launches. The first segment consumed nine measured launches and a possible tenth. The second consumed eight. No other live calls were made.

The extra `session: fresh` sample was dropped to stay within the cap. The first restricted task used the default per-task mode with no prior session; the fresh worker in the delegated case also used a new session, identical instructions and title, 677 prompt bytes, 12,220 input and no cache read. Compare those with the two persistent rows. Thread IDs varied. A new native session does not preclude a provider cache hit. The `read` case ran in the second home, so its comparison to the idle project is illustrative. All completed cases had one step per launch except the file read; no other tool events were observed. Both supervisors stopped and the disposable homes were removed. The operator did not supply answers or change the model.

## Interpretation

- **Base overhead.** The minimal direct request already reported 12,108 input tokens. The wrapped version added 111 (0.92% relative to minimal), including member instructions, context and the response protocol. Replaying those exact bytes directly matched the Noxlet count. The baseline includes the native environment and requested task; this does not attribute all 12,108 tokens to a particular system prompt. Moving the identical request to the project directory changed the count by 626 even with tools denied. Compare within a directory, not across different discovery roots.
- **Context.** Toggling denial without using tools did not change the observed input count. Project instructions added 435 input tokens without changing Noxlet prompt length. One catalog entry plus loading guidance added 70 input tokens compared with idle project tools. Explicit activation increased the argument by 1,837 bytes over the idle case but failed acceptance. The read took two steps: 11,602 input, then 2,048 input and 9,599 cache reads. This is why a tiny argument alone cannot predict a tool-using run.
- **Reuse.** The resumed task had fewer input tokens but many more cache reads. Adding the two counters as a descriptive volume gives 12,386 versus 12,220 on the first persistent task. Reuse did not reduce that volume or elapsed time here. This arithmetic is not a pricing formula; do not compare only the `input_tokens` field when cache behavior differs.
- **Coordination.** One submitted task produced three launches (lead, worker, lead); two explicit submissions produced two (worker, checker). Both passed the same external assertions. The latter saved one launch and 1,419 prompt bytes. Input plus cache reads was 24,458 versus 37,107, about 34% lower in this sample. The dependency path required the caller to know the graph. This does not demonstrate equivalent judgment on ambiguous work, a live multi-member review, or fewer calls for a single autonomous assignment.

These observations support the [team guidance](../../../docs/cli.md#choosing-a-low-overhead-handoff). They do not reconstruct the earlier verifier's token breakdown, establish monetary savings or justify changing runtime defaults.

## Review

Checked the recorded counters against the scenario totals and the current CLI's `step_finish` aggregation. `just check` passed formatting, Clippy, 79 control-loop tests, 11 project tests and 16 strict OpenSpec validations. `git diff --check` passed and 45 local documentation links resolved. This change contains documentation and OpenSpec artifacts only. Temporary binaries, measurement scripts and worker state were removed.
