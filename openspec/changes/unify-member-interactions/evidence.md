# Proposal review

Working tree at `356fe00` with the existing company changes. Reviewed the member dispatch in `src/cli.rs`, the restricted path in `src/execution.rs` and `src/supervisor.rs`, and adapter prompts and output parsing in `src/worker.rs`. Restricted workers have no command channel today. The operator selected one caller-aware CLI, explicit project tools for coordinators and text-only responses for restricted members. The [adapter matrix](design.md#one-cli-two-execution-profiles) records the migration and grant requirements. This decision does not itself grant tool access.

`openspec status --change unify-member-interactions` reported all four proposal artifact groups complete. `just check` passed formatting, Clippy, 91 control-loop and 19 project tests and 32 strict OpenSpec validations. These checks cover current behavior and proposal validity only. No runtime changes, company assignments or provider calls for this proposal.

## CLI implementation · 2026-12-29

Working diff on `change/unify-member-interactions` based on `356fe001892a0098153b6181c0c5e1f79c3f54fe`, including the existing company files. No live agents or subscription calls. All executable probes used disposable state and fixtures.

### Before

- Against a pinned pre-change binary, `report` from a live member returned `member_denied`. The new `member_cli_repairs_handoff_and_retrieves_exact_result_after_restart` test initially failed with the same refusal for `whoami`.
- Operator intake refused an 8,528-byte title. A child title of 1,025 copies of `Я` failed `invalid_title`. The prior [boundary and navigation probes](../establish-autonomous-company/evidence.md#l02-autonomous-product-discovery) also reproduced the 8,192-byte evidence ceiling and the indirect parent path. Pending approval showed `d1 · Approval · t2`; the receipt only said `Resolved d1.`. JSON `requester` was `operator`, `task_id` was `t2`.

### After

- `just check` passed formatting, Clippy with warnings denied, 95 control-loop tests, 19 project tests and 32 strict OpenSpec validations. `git diff --check` passed. The checkout `config validate --json` resolved 13 members. The test workers now exercise actual CLI calls and plain replies on OpenCode and plain replies on Claude Code.
- A separate pinned build with a fresh home, one slot and `test/fixture` returned the `lead` identity, limited help and scope. The 2,050-byte title was refused with a size, limit and remedy. In the same attempt, `task --body-stdin` passed the exact 8,527-byte Russian multiline brief to `t2`. The caller yielded, the child requested input, and `decision answer d1 alpha` while stopped linked `task show t2` and `task show t1`. Both completed on generation two with four launches, no errors and no active workers after shutdown. The operator JSON path does not receive UI-only fields.
- Separate probes and regression cases cover a child already complete before a multi-target wait, key replay across generations, changed-body approval refusal, late/forged callers, revoked grants and literal JSON output. A refused blank explicit result was corrected to 12,000 bytes during synthesis-only recovery; the existing child and superseded decision were not duplicated. A forced stop after `complete` staging produced `interrupted` with no result. Nonzero exit after staging also failed. The five-minute wall timeout after staging was not run; timeout and stop share the worker shutdown path. Lost owner and exact-generation reconciliation remain covered by the control-loop suite.
- `python3 scripts/rehearse-company.py` completed the scripted seven-member exercise on a copied controller: 20 fixture launches, consultation, refused CPO handoff, review blocker, correction, independent recheck, interrupted writer and assisted recovery. Final supervisor stopped, no active workers. The fixture's selected problem and opinions are scripted.

### Review and limits

Reviewed the caller boundary, transaction before receipt, exit fencing, stopped answer and CLI rendering against `REVIEW.md`. Version 17 refuses old state; retain schema 16 with its old binary. Trusted members run as the host user. Synthesis-only restricts Noxlet actions, not arbitrary shell effects. No real model, Linux, subscription usage, production migration or release was exercised. The L03 comparison with real models remains unverified for this version.

## L04: Autonomous Product Discovery · 2026-12-29

**One operator assignment, no mid-run intervention.** CPO recorded `r1` and wrote three English initiative files in the disposable checkout. All three were independently inspected and transferred byte-for-byte to the repository backlog after shutdown. The operator supplied the mission, participant roles, requirement for three investigations and two consultations, allowed writes and fixture infrastructure. CPO chose the scenarios, handoffs, timing and priorities. This proves one discovery cycle, not autonomous implementation or unattended operation.

### Controls and trace

Working diff at `356fe00`, macOS, pinned development binary reporting 0.1.0, schema 17, SHA-256 `b51c52ef8a898d38f13a85c16ddf3cc429a7baeae406692b7b458ffef30d7101`. `just --command cargo build --locked` and `python3 scripts/rehearse-company.py` passed before the live run. OpenCode 2.5.1, isolated project `c20dcf8f872ff8c1…`, fresh home, one slot, depth one, 20 launches per root within a 30-launch trial ceiling and 1,350 s deadline. No previous findings, company trial records or OpenSpec index in the candidate. A reduced six-person roster used project tools, including a trial-only tool grant for researcher. No development or publication. All 83 pre-existing files matched their initial hashes. Only the three initiative files appeared outside disposable scratch.

`task --to cpo --skill product-discovery --body-stdin "L04 Autonomous Product Discovery"` created `t1` on `th1`. CPO queued `t2` UX, `t3` onboarding and `t4` researcher, asked CTO `m1` and COO `m2`, and yielded once. The last delivery `x6` requeued `t1`. Replies `m3` and `m4` correlated to `m1` and `m2`. CPO resumed once, referenced task and report state, wrote the backlog, recorded `r1` and finished in plain text. The operator neither relayed results nor corrected instructions. Child titles were 94, 110 and 111 UTF-8 bytes; bodies 1,903, 2,052 and 2,257 bytes. Results of 24,213, 9,032 and 14,759 bytes all exceeded the old 8,192-byte limit and were accepted. No retries, failed attempts, pending decisions or duplicate assignments.

### Independent checks and priorities

The scratch wrappers named in the initiative files were trial-local. For equivalent offline replay use the pinned binary with a disposable project directory, sibling state and HOME, `NOXLET_MODEL=test/fixture` and `NOXLET_OPENCODE` set to the absolute `tests/fixtures/worker.sh` path. Use only a trusted local fixture for execution. The nested jobs are not subscription launches.

1. [Identify the reviewed draft](../../../.noxlet/backlog/identify-reviewed-draft.md) — **selected**, CPO. On two fresh queues, issued one draft then a review with `--after t1`, and two identically titled drafts then a review with `--after t2`. Before execution `blocked_by` showed the right ID. After completion and stop, neither `task show` (text and JSON) nor the review's row in `report --json` identified the prerequisite. Read-only SQLite inspection still showed `(2,1)` and `(3,2)` in `dependencies`. Two and three fixture launches respectively. This is a visibility gap, not loss of the relation or proof of a wrong review.
2. [Uncertain operator submission](../../../.noxlet/backlog/recover-uncertain-submission.md) — investigate. Repeated unkeyed operator `task` calls created distinct queued IDs without attempts; `task --key` returned `member_required`. Deliberate repetition does not establish duplicate execution or billing.
3. [Resume a queued question](../../../.noxlet/backlog/resume-queued-question.md) — defer. Onboarding stopped at the expected `untrusted_project` refusal. After the measured run the operator verified in a separate fixture that trust, start and `wait` recovered the original message once. After stop/start, one attempt remained. No lost answer observed.

### Accounting

| Member | Route | Launches | Worker ms | Input / output tokens |
| --- | --- | ---: | ---: | ---: |
| CPO | Astra high | 2 | 262,996 | 139,854 / 6,865 |
| UX | Astra high | 1 | 195,645 | 96,971 / 5,886 |
| Onboarding | Sol | 1 | 128,571 | 77,556 / 4,667 |
| Researcher | Sol | 1 | 109,332 | 57,357 / 4,175 |
| CTO | Astra high | 1 | 90,867 | 74,249 / 2,296 |
| COO | Astra high | 1 | 79,819 | 46,431 / 2,590 |

`report --json`, task and thread details, `decision list`, `log` and `status` reconciled 7 acknowledged attempts, 4 completed tasks, 2 completed deliveries, 167 adapter steps, 160 tool events, 492,418 input and 26,479 output tokens. Wall time 869.6 s versus 610.8 s of supervised windows in L02. Fewer launches did not mean less time or input. Scenarios, tool access and operator effort differ; no controlled cost claim. Billing and remaining quota unknown. Supervisor stopped, zero active workers, no remaining trial processes. Private state and credentials removed after verification.
