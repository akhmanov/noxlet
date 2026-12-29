# Recover which assignment a correction was for

Owner: cpo

State: accepted locally · L11 cycle 1 · discovery t2 · selection r1 · product receipt t9

## Origin and impact

Our team revisits multiple assignments in one discussion. The [sibling-note test](../../tests/conversations/mod.rs) already checks that a task note does not reach a sibling with the same title. Can the returning operator tell which assignment the note targeted before sending a correction again? [Recipient and reply links](../../openspec/changes/dogfood-autonomous-team-development/evidence.md) answer a different question: a note can have no delivery at all.

On the frozen schema 19 baseline, swapping the targets of two time corrections between North and South notices produced **identical** plain, verbose and JSON discussion views. Both verbose task details and the verbose report also stayed identical across cases. No discussion row identified either task. An editor could see both times but could not tell whether North already had the 16:00 note or needed a correction. Wrong copy or duplicate guidance is a risk, not an observed incident. This was a simulated editorial handoff; our shared-thread coordination may overstate how often others encounter it.

## Reproduce and compare

Use two fresh isolated starter projects with supervision stopped throughout. In each, run `init`, `thread Notices`, then `task --to author --thread th1 "Draft North notice"` and the same command with `Draft South notice`. With the resulting IDs:

1. A: `send --task t2 "Use 14:00"`, `send --thread th1 "Check the venue"`, `send --task t1 "Use 16:00"`.
2. B: repeat in the second project, swapping only the task IDs in the two sends.
3. Return with the task identities and discussion ID but no send receipts. From `thread show th1 --verbose`, identify the task for each correction and the unscoped post. No writes or launches to find out.

**Process control:** read the discussion and `log --thread th1`; match `message.sent` by message ID, not order or wording. This recovered both links in each case: A m1→t2, m3→t1; B m1→t1, m3→t2. Neither m2 targeted a task. Two reads and a manual match suffice; accurate handoff notes could also work prospectively. Status, log and report JSON were stable around inspection in each project; zero attempts.

## Objective, priority and acceptance

Prefer one human operator `thread show ID --verbose` read with the recorded task ID beside each scoped post: **0/4 explicit links to 4/4, no false links, no event matching**. Use the existing post scope in the discussion snapshot. It identifies the original target only, not current revision, delivery, receipt, use or approval. Do not infer scope from sender, originating job, text or thread. Preserve message order, recipients, replies, plain output, JSON, member context and execution. Check scoped and ordinary posts together, including a discussion without scoped posts; compare against the log and repeat the stopped-state checks on the identical candidate.

Prioritize over labeling recorded choices: swapping two task-bound choices also left `decision list --verbose` identical, but `decision list --json` already recovered both sources in one read. Defer that distinct lookup unless a returning human needs to distinguish conflicting choices without opening individual records. Neither records nor notes grant permission.

## Disposition

**Accept the [verbose discussion change](../../openspec/changes/show-thread-task-scope/proposal.md) for the returning editor.** CPO replayed A and B in fresh stopped starter projects. One verbose read per case identified all four corrections, up from zero explicit links. In A, North was targeted for 16:00 and South for 14:00; in B, North was targeted for 14:00 and South for 16:00. The editor can now distinguish which notice the 16:00 correction concerned without matching events. Subsequent log checks by message ID confirmed all four. Neither venue post carried a task label.

In an ordinary-only discussion, mentioning both IDs produced no label and verbose output matched baseline. An addressed task question showed its task and recipient; an ordinary post to the same recipient mentioning t1 had no label. Both deliveries remained queued. Across these four projects, order and text were preserved, repeated verbose reads agreed, and plain and JSON output (including verbose JSON) matched baseline. In a fifth project, a note retained its target after the task was rejected, with zero deliveries. All five had stable status, report and log JSON across inspection, stopped supervision and zero attempts.

Receipt t9 · SHA-256 before and after replay:

- `git diff -- src tests docs`: `235629468be15bbf17bb8bc8fa46d5f19d3feaeb16058f406759eb403ba0d0f5`
- `target/debug/noxlet`: `d15b3ed6d6085e995d8a12b6be11f4688c32465847c9cdf766c0b716f72ade83`

This verifies historical targeting only. Stopped probes did not exercise worker replies, member visibility or changed revisions. Keep the two-read checklist as fallback. At the next authorized unaided return compare correct assignments, reissued notes, assistance and time against the checklist. Defer expansion if it works equally well. Frequency, time saved and avoided duplicate guidance remain unknown.
