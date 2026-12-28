# Assignment 1: first use · 2026-12-28

**Accepted without unplanned intervention.** Base `76179e0`, macOS. The deliverable was a verified walkthrough and a minimal correction. The tester proposed the PATH fix. The external operator independently reproduced the issue, found a second problem in the following example, edited the README and verified both blocks. No runtime change.

## Team run

One direct assignment to the repository `tester` through a pinned Noxlet controller, OpenCode and `niner/cx/gpt-6.2-sol` with no explicit effort. One slot and a one-run ceiling. The disposable candidate contained the original README, TESTS.md, the prebuilt binary and an empty demo directory. The tester used a clean shell with no provider settings or inherited member context for the separate demo. Only the outer tester used a model. No follow-up questions, retries or manual handoffs. The controller stopped; temporary state and worker home were removed.

| Wall time | Worker time | Launches | Steps | Tool events | Prompt bytes | Input / output | Cache read / write |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64.2 s | 63,514 ms | 1 | 13 | 12 | 1,575 | 39,224 / 2,201 | 145,901 / 0 |

Adapter-reported cost was zero, not independently verified billing. The tester observed exit 127 for `noxlet init`, then confirmed the checkout binary worked by explicit path. An unknown recipient failed with exit 1 and left the single queued task intact. The external controller inspected the demo's `author` and `editor`, queued `t1`, stopped supervisor and empty worker list before cleanup.

## Independent reproduction and acceptance

1. Copying the original queue block into `/bin/sh` with only system commands on PATH failed at `noxlet init`: command not found. The text explained the binary location but the commands assumed a global installation. Adding the checkout's `target/debug` to PATH fixed the lookup.
2. Running both original examples literally after that fix created `Newsletter` as `th3`, but put both messages and the final task in the first task's `th1`. The old comment required manual substitution. The updated sequence uses `th3` and explains when to substitute another ID.
3. Executed both updated README shell blocks verbatim in one fresh `/bin/sh -e` session. A disposable source copy with spaces in its path retained the checkout team, started without a build directory or installed `noxlet`, and used the available Rust toolchain and cached dependencies with Cargo networking disabled. `just run --help` built the binary. The starter listed `author` and `editor`, `t1` was queued for `author`, and status showed one queued task, a stopped supervisor and no workers.
4. Independent JSON inspection found no messages in `th1`, two in `Newsletter` (`th3`), the queued delivery addressed to `editor`, and `t4` attached to `th3`. No worker attempts were recorded. The only database belonged to the demo; checkout configuration was byte-identical and no default user state was created.

This verifies the offline path with prerequisites available on macOS, not a Linux installation, a second human operator or live execution of the example queue.

`just check` passed formatting, Clippy, 82 control-loop tests, 11 project tests and 18 strict OpenSpec validations. `git diff --check` passed.
