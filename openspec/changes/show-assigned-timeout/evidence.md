# Assigned timeout inspection evidence

L14 c1/t1, decision r1, CTO t5. Baseline `change/l14-candidate` at `fa81eef2ee1e66ddcc9a414788166c818e7c4ab5`. Before product edits, `git diff -- src tests docs README.md | shasum -a 256` returned `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.

At baseline `src/ui.rs:802–809` omits the assigned cap. `src/team.rs:598–599` resolves an unset value to 300 and `src/jobs.rs:246–248` applies the lower startup bound. This establishes a display gap, not the cause of previous timeouts. `openspec validate show-assigned-timeout --strict --no-interactive` passed before product edits.

## Reproduction and freeze

Developer-1 t6, the only product writer, ran `just --command cargo test --offline --locked --test control_loop -- verbose_task_shows_pinned_timeout_cap_after_an_increase` before the renderer edit. It failed (exit 101, one failure): queued t1 at zero attempts lacked `Pinned timeout cap: 300 s` after the writer setting rose to 900. With the new verbose field the same test passed. The same command with `timeout_limits_are_bounded_and_can_be_shortened_after_intake` also passed (one test per filter). Both passed again after assertion formatting. `just --command cargo build --offline --locked` and `git diff --check` passed.

Frozen 2026-12-30T03:43:33Z, same HEAD, cumulative product SHA-256 `093b22dfbe1da15cd17ece5fba169924cd0056a73df2b56783a6a33d05908636`. CTO inspected t6 and the diff: only `src/ui.rs`, `tests/recovery/mod.rs`, `docs/cli.md` and `docs/operator-guide.md`. The only production addition renders `t.assignment.agent.timeout()` with seconds in the verbose human branch.

## Independent verdicts

CTO t5 issued separately keyed t7 and t8 and yielded once on both. Both verified the freeze above before and after their checks. CTO inspected both task results and attempt reports.

- **Tester t7 PASS.** In two clean stopped projects, read identically titled tasks for the same writer in reverse ID order using `task show ID --verbose` before team or JSON checks. Default pair: t1 300 s, t2 900 s (2/2). Explicit pair: t1 120 s, t2 900 s (2/2). No extra lookups for the cap. Team showed 900 s in both. Pipes and a 20-column terminal retained ID, label, value and unit. Ordinary concise detail and lists omitted the field. JSON and verbose JSON were byte-identical per task, with the unset value absent and explicit values retained.
- A separate pending approval d1, assigned at 75 s before an increase to 900, agreed with task detail at 75 s and remained pending. Status, task list, report, decision and log snapshots matched across repeated inspections in all three projects: no added jobs, generations, attempts, decisions or charges. The tester corrected an empty PTY capture caused by closing the slave too early and reran in fresh scratch. The reverse fixture test passed independently.
- **Reviewer t8 PASS**, no findings. Source-only review traced the stored assignment through `src/store.rs` and `src/cli.rs:865–887` to human output, checked approval scope against the same pin and followed the lower launch limit through acknowledgement to `src/trace.rs`. Both guides, regression coverage, output boundaries and authority matched scope. Verdict 2026-12-30T03:46:35Z, 182 s from freeze. One first-pass review, 121.425 s worker time; no rescue or product rework. One observation does not establish a general speedup.

## Technical disposition

**CTO t5 PASS, R1.** In a separate clean fixture project, assigned `HANG` at 900 s, changed startup to 1 s and verified the documented `report --task t1 --json` had no attempts before launch and exactly one acknowledged generation 1 attempt limited to 1 s after timeout. Human detail showed a 900 s cap both times. Stopped the fixture and removed scratch.

`CARGO_NET_OFFLINE=true just check` passed formatting, Clippy with warnings denied, 162 control-loop and 23 project tests (zero failed or ignored), and strict validation of all 49 changes. CTO rechecked the cumulative product hash after verification; no drift or operator intervention. No persistence or execution changes requiring upgrade or restore.

Member reports: six technical launches (three CTO t5 turns and one each for t6, t7, t8). CTO and reviewer used `niner/cx/gpt-6.3-astra#high`; developer and tester used `niner/cx/gpt-6.2-sol` (225.160 s and 202.607 s respectively). No retries. Final CTO duration and usage were unavailable during this turn. No real adapter probes, measured time savings or evidence of avoided timeouts. CEO to route CPO scenario acceptance on this exact freeze.

## Product acceptance and allocation

**CPO t9 ACCEPT; CEO r2 accepted locally.** CEO recorded the read-only CPO result and verified the t5–t9 receipts and unchanged product hash `093b22dfbe1da15cd17ece5fba169924cd0056a73df2b56783a6a33d05908636`. In two fresh stopped queues, CPO identified 4/4 assignments from verbose human detail before checking team settings and JSON. For 500 seconds of work, both older tasks (120 and 300 s) were excluded by their caps; the new tasks (900 s) were not guaranteed that much time. Zero errors, extra ceiling lookups or operator assistance. Repeated reads preserved scratch hashes, zero attempts and generation zero. CPO relied on t7 for narrow and approval controls and t5 for the actual shorter launch. This scripted result does not establish broader demand. Compare an unaided returning editor with the JSON procedure before generalizing.

The Founder supplied the isolated candidate and controller. No unplanned rescue, correction round, approval, integration or publication. At CEO close, member status and report showed 15/60 charged, six resumes, zero failed launches or retries and 1,835.161 summed worker seconds for 14/15 launches (closing turn in progress). External allowance and provider ceiling unknown. COO m7/m8: the focused review met the first-pass target of under 160 s; the earlier L11 replacement itself took 119.7 s, so no causal improvement is established. CEO discovery took 195.502 s before advice. Next test: send the strongest signal directly for product and technical assessment, target under 120 s on the first CEO turn, retain independent gates and reverse if effort shifts downstream, alternatives are missed or rework increases.
