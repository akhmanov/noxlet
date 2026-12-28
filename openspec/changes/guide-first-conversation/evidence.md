# First conversation · 2026-12-28

macOS, working diff against `cd812ba`. The initial implementation checks used disposable projects and homes under the build directory with no real agents, provider logins or paid calls. The subsequent authorized UX audit is recorded below.

## Baseline and routing

On the original binary, `init` followed by `ask "1+1=?"` printed only `Asked @author · th1 · m1`. `thread show th1` revealed a queued delivery. `start` required an environment variable. `doctor` returned success but actually added `m2` and a second delivery. The five initial focused regression scenarios failed before implementation.

In a disposable copy of the repository team and skill catalogs, `team --json` included both `ux` and `onboarding` in the coordinator's delegation targets. Each direct `task --to` returned the requested member. Local routes resolved to the careful and fast profiles respectively. No specialist runs were launched; findings here come from direct CLI probes.

## Candidate

- `just check`: formatting, Clippy, 90 control loop scenarios, 19 project tests and 27 strict OpenSpec validations passed. `git diff --check` passed.
- Reviewed operator-only dispatch, committed message and delivery identity, the foreground child grant, the executable selection boundary and tool checks. Identical questions produced distinct linked replies. Key replay, pause, failure, stopped reads, slow asynchronous delivery and two-turn chat passed. Tests also rejected checkout-provided trust and automatic executable selection, a mismatched environment grant and a noninteractive login.
- With a pseudo-terminal, exercised the starter in a fresh home with an absolute fixture directory on PATH and no Noxlet exports. Checked default cancel, trust once, stop, refusal of another unattended start, persistent trust, separate project tool denial and consent, restart and revocation. A local login stub verified `auth login --standalone test`, isolated HOME and working directory, and absence of an inherited test secret. The fixture answered the original queued `m1`, then a running `ask` and a separate chat. A stopped chat printed the pending message ID and returned. A misleading installation hint found during this probe was corrected and checked again.

## Gaps

No live provider or real human onboarding session, Linux run, or five-minute wall-clock expiration trial. Offline diagnostics report authentication as unknown. `/exit` ends the chat client; `stop` controls supervision separately.

## Independent UX audit · 2026-12-28

One authorized direct task for `ux` in a fresh session. The pinned controller and isolated candidate were outside the checkout. The auditor received a goal (first answer and follow-up), installed candidate binary, public documentation and a qualified local `test/fixture` worker, without a command sequence. No delegation, operator answers or retries. A preparation script initially stopped before intake on an overly restrictive brief length check; no worker ran on that attempt.

OpenCode 2.5.1, `niner/cx/gpt-6.3-astra`, high effort, project tools. One launch, 139.0 s wall time, 138,719 ms worker time, 18 steps, 17 tool events, 2,823 prompt bytes, 46,556 input and 4,763 output tokens, 135,087 cache reads. Reported cost zero; billing not independently verified. Both supervisors stopped. Temporary homes and state were removed.

**Goal reached with one failed start.** The controller verified two completed deliveries, two attempts, four messages in General and no failed delivery. An independent clean noninteractive replay confirmed the following open findings:

1. **Blocking:** `setup --model test/fixture` suggests reviewing permissions at `start`, but without a terminal `start` exits 1. `trust` followed by `start` works. Distinguish terminal permission review from the explicit noninteractive grant in next-step guidance.
2. **First hesitation:** `doctor` shows unknown authentication and a login command beside the required trust check. The fixture needed no login. Make login conditional on the provider without claiming credentials are verified.
3. **Discoverability:** successful `ask` shows the answer and IDs but no continuation hint. The auditor consulted help and used `--thread th1`. A separate replay verified two plain asks already share General; no context loss was observed. Explain when to repeat `ask` and when to specify the thread and recipient.

The auditor's `ask --no-wait` and repeated `wait m3` after shutdown did not duplicate work. Independent replay confirmed `m2 → m1` and `m4 → m3`. Fixed fixture answers verify routing, not semantic recall or live authentication. This was an AI audit without a TTY, not a human usability study.

## Audit corrections · 2026-12-28

The focused CLI regression failed on the previous unconditional interactive guidance. With the working diff, a pseudo-terminal still allowed review at startup; without a terminal, `doctor` suggested `setup --model provider/model` and setup directed the user to `trust` before starting. Login now appears after next steps and is explicitly conditional. The human answer included the real `--thread th2 --to writer` on a non-first thread.

A separate probe found that the first continuation hint for `ask --task t1 --to editor` selected the thread instead of the task. Event receipts expose `task_id`, not the internal `job` value. After correction, executing the printed command with a second question preserved both `t1` and `editor`, with replies linked to `m1` and `m3`. The focused test covers this case. `just check` passed formatting, Clippy, 90 control loop scenarios, 19 project tests and 26 strict OpenSpec validations. `git diff --check` passed.

## Independent onboarding replay · 2026-12-28

One authorized fresh `onboarding` assignment under the pinned controller, OpenCode 2.5.1, `niner/cx/gpt-6.2-sol`, project tools, no delegation, retries or operator interventions. The candidate had the updated operator guidance and ordinary thread continuation, before the separate task-specific correction above. The reviewer received the public README, CLI documentation, binary and offline fixture without the UX report. Wall time 94.3 s, worker 94,011 ms, one launch, 15 steps, 14 tool events, 3,041 prompt bytes, 51,118 input and 3,446 output tokens, 177,819 cache reads. Reported cost zero; billing not independently verified.

**Accepted without intervention.** With no TTY the reviewer used the documented explicit model and trust steps, then the displayed continuation command. Login guidance prompted a moment of hesitation but was understood as conditional; no login was attempted. Independent inspection confirmed General contained two questions addressed to the same member, replies linked to `m1` and `m3`, and exactly two successful first attempts. In a separate fresh project the reviewer intentionally withheld trust, then the model, before recovering the queued question. Both refusals consumed zero attempts according to the reviewer. Independent post-restart inspection verified one question, one matching reply and one successful first attempt. All three supervisors stopped and disposable state was removed.

The reviewer observed that `chat` with closed stdin exited silently without adding a turn; the README now explains EOF and recommends `ask` there. No human test, live demo-provider login, interactive session or Linux run in this replay.
