# One assignment, five members · 2026-12-28

## Baseline and controls

macOS, branch `change/dogfood-autonomous-team-development`, base `67d1735`. Built with `just --command cargo build --locked` and copied the executable outside the disposable candidate. The candidate had its own build directory, copy of the Rust toolchain, fixture workers and scoped instructions. The controller used separate project state and a fresh worker home. The active trial applies only to this checkout, not the `init` starter team.

- Reproduction: a group message to two members and another question to one produced three `checked` replies. After completion, terminal `thread show th1` named neither the recipients of the two posts nor the source of any answer. JSON identified all three `reply_to` links. A separate restart probe including a context-only post, subscriber, failed delivery and queued delivery failed on the missing group recipients at the baseline. Unsubscribing before dispatch correctly revoked the subscription-only delivery; the historical-recipient check unsubscribes after completion.
- Offline `config validate --json` resolved five members without creating state. With no provider credentials, `task` selected `nox` and explicit assignments selected each of the five members. With the default tool-denied profile, all four specialists were refused with `policy_denied` before launch. The coordinator ran without tools.
- An isolated local executable simulated the four sequential handoffs. The first mock read the wrong argument and exited; correcting the test harness to read the prompt after the model selector allowed a clean run in new state. The coordinator completed on generation 5, each specialist on generation 1, with one slot. No real model calls in these checks.
- The [change index](../../README.md) distinguishes historical proposals and current work. The previous finance qualification was retired as unsuccessful, not verified or synced as a current contract.

## Authorized live assignment

One operator task, no explicit recipient, one slot and a 13-run ceiling. `nox` coordinated through terminal delegation without project tools. Specialists shared the disposable candidate under `NOXLET_PROFILE=trusted`; read-only assignments were instructions, not OS restrictions. Local profiles selected OpenCode 2.5.1 with Astra high (`niner/cx/gpt-6.3-astra`) or Sol (`niner/cx/gpt-6.2-sol`, no explicit effort). The operator supplied the OpenSpec scope, allowed files and acceptance cases before launch. The team chose the display and managed all handoffs. No operator answers, retries or manual edits during execution. Wall time 713.8 s, 13 of 13 worker runs, no pending questions, supervisor stopped.

| Member | Model | Runs | Observed ms | Input tokens | Output tokens |
| --- | --- | ---: | ---: | ---: | ---: |
| nox | Astra high | 7 | 60,231 | 31,760 | 1,595 |
| architect | Astra high | 1 | 89,059 | 61,026 | 896 |
| developer | Sol | 2 | 422,679 | unknown | unknown |
| tester | Sol | 2 | 74,583 | 76,942 | 1,462 |
| reviewer | Astra high | 1 | 66,629 | 65,285 | 942 |

Worker runs are not individual provider requests. The available rows sum to 235,013 input and 4,895 output tokens, excluding the developer. The adapter reported zero cost on the four complete rows and unknown for the developer. Total cost and repeated context volume are unknown.

1. The architect proposed deriving recipients from the ordered delivery snapshot, retaining original message order and identifying replies by source ID.
2. The first developer run (`t3`) **timed out** after writing the implementation, tests and docs. Its failure remains part of the result. The tester independently ran all 26 conversation scenarios and checked formatting. The reviewer found no blocking defect but flagged missing baseline evidence.
3. The coordinator delegated a baseline simulation and a recheck. The developer reported temporarily restoring the old rendering and observing the expected failure, then restoring the patch. The tester reported the targeted scenario passed. Neither had access to the frozen controller. These two extra handoffs consumed the last four runs including coordinator resumptions.
4. `nox` finished `t1` and recorded `r1`: show recorded recipients and explicit reply links inline. Current subscriptions would misrepresent history, and separate lines for every successful delivery would add noise. The verified rule is documented in [Conversations](../../../docs/cli.md#conversations).

## Independent acceptance

Compared 55 candidate inputs with `67d1735`; only `src/cli.rs`, `tests/conversations/mod.rs` and `docs/cli.md` differed. Reviewed the code and transferred the test first. `just --command cargo test --offline --locked --test control_loop -- addressed_posts_are_durable_correlated_and_not_tasks thread_delivery_failures_do_not_look_like_task_success` failed both scenarios on the unchanged base production code: the actual lines lacked recipients and reply IDs. The identical command passed both after applying the renderer. `cmp` confirmed identical candidate and integrated Rust source and tests. The docs also include this checkout's new local profile example.

An independent fixture compared the pinned and new binaries on the same stopped SQLite database. It covered a context-only post, an explicitly addressed member plus subscriber, unsubscription after completion, a second question to the same member, three identical answers, failed `x4`, queued `x5` and a restart. The terminal showed the historical recipients and correct reply links. Parsed `thread show --json` snapshots matched and the log was unchanged by inspection. The CLI groups deliveries only on the human output path. `conversation::show` reads messages and deliveries in one transaction; the renderer never changes membership, dispatch, recovery or storage.

This trial covers a bounded local change, not concurrent editing, unattended deployment or Linux. See the [prioritized follow-up](../../../ROADMAP.md#next-backlog-from-the-trial).

## Final checks

`just check` passed formatting, Clippy with warnings denied, 76 control-loop tests, 11 project tests and 14 strict OpenSpec validations. `git diff --check` passed. Offline `team` inspection confirmed the five local routes. The model selection lives in ignored `noxlet.local.yaml`; a fresh checkout can select its own profiles.
