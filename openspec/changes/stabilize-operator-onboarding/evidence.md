# Operator onboarding audit · 2026-12-28

Candidate on `change/stabilize-operator-onboarding`, base `307beb6`. This work is separate from the overnight acceptance trial.

## CLI findings

| Reproduction | Change or recommendation |
| --- | --- |
| The same two-member roster printed identical output with and without `default_member`, although a plain task had different outcomes. | `team` uses the intake rule to show the default or sole recipient, explain `--to` when ambiguous and point to configuration when empty. The routing test failed before this change and checks that inspection never initializes state. |
| `task`, `team`, `thread`, `config` and `log` help left operations or selectors unexplained. | Explain the existing flags, the difference between participation and subscription, the initial queue sequence, readiness and shutdown. |
| An empty `report` printed four lines including `No attention.`. A queued task also produced `No requests.` and `No usage.`. `status` showed mostly zero-valued JSON counters in text mode. | Suppress empty report sections, show a single empty-state message and list nonzero state counts. The new empty-report test initially counted four lines. Machine snapshots retain the original fields. |
| `config` showed a worker limit per member although `--workers` and `--member` conflict. | Show the worker limit only at project scope. Verified the CLI refuses both flags together. |
| `config` and `config show` produced identical saved preferences. `team --json` and `config show --effective --json` returned identical resolved snapshots. | Teach `config` for saved preferences and `team --json` for resolved routes. These are the two candidates for consolidation if command removal is requested. Keep the existing spellings for this audit. |
| Similar-looking commands have different effects. | `decision` lists unanswered questions, `decision list` lists records. `status` summarizes supervision, `worker list` exposes live processes. `task --after` takes task IDs; `log --after` takes an event sequence. Retain the distinctions and clarify help. |

Verified precedence with a project model, saved member override and environment override, plus a separate unconfigured member. Environment won, clearing it exposed saved preferences and resetting preferences restored the project model. Concurrency followed environment 4 → saved 3 → YAML 2. Reviewed the CLI and routing diff: assignment intake still resolves explicit, default or sole member, and no new operation or permission was added.

## Custom team and platform checks

On an isolated Alpine Linux 3.24.4 container (`aarch64`, musl, Rust and Cargo 1.96.1), installed `cargo gcc musl-dev`. Only source, the locked manifest, starter example, README and tests were copied; no host directories or credentials were mounted. Installed the executable from source and exercised it as an unprivileged user outside the checkout. The README demo reported `author` as default, `t1` queued and zero workers. The [custom YAML and commands](../../../docs/cli.md#start-your-own-team) in a directory with spaces selected `writer` by default, queued `editor` behind the draft, and showed the blocker. A third assignment asked for input. After stopping, answering `d1` offline and restarting, all three were done, four launches and one resolution were logged, and only `t3` reached generation 2. The stopped supervisor had zero active workers. The fixture used distinct saved model routes for the writer and editor.

The installed example used a clean build directory and a temporary user prefix. An earlier root-prefix install and an unprivileged install with a pre-fetched registry both worked. This tests local workers on one Linux architecture, not Linux provider login or distribution packaging.

## Independent operator rehearsal

An external coordinator used a separate pinned controller, disposable project, isolated home and one authorized `tester` launch through OpenCode on `niner/cx/gpt-6.2-sol`. The tester could read the guide and create a YAML file. A wrapper selected the demo root, fresh state and a fixture executable; no provider was contacted by the nested project. The tester chose `drafter` and `checker`, validated both, encountered `missing_model`, saved `test/fixture`, queued `t1`, stopped at `d1`, answered `alpha` offline, confirmed a competing answer was refused, restarted and inspected the result. Independent inspection confirmed `drafter` was the default, one waiting and one completed attempt, result `checked`, no extra task and clean shutdown. No intervention or retry was needed.

The outer run took 64.4 seconds, 29 steps, 28 tool events, 1,622 prompt bytes, 78,631 input and 1,201 output tokens, 508,365 cache reads and zero cache writes. Reported cost zero is not verified billing. The tester identified one concrete gap: `missing_model` did not mention how to save a fallback. Reproduced that message with a failing CLI assertion and added the `config set --model` hint. This was an AI rehearsal with a supplied fixture, not the roadmap's independent human setup checkpoint.

## Verification

Final Linux candidate: repeated from a fresh Alpine container without a shared registry or build cache. As an unprivileged user, `RUST_TEST_THREADS=4 cargo test --locked --all-targets` passed 82 control-loop and 13 project tests. `cargo install --locked --path . --root "$HOME/.local"` produced `noxlet 0.1.0-dev`. From outside the checkout, reproduced missing model selection, used the suggested saved fallback, obtained `checked` from a fixture task and confirmed stopped state with one done task and no workers.

macOS: `just check` passed formatting, Clippy, 82 control-loop and 13 project tests, and 22 strict OpenSpec validations. Installed from the checkout with `cargo install --offline --locked --path .` into a disposable prefix. Ran the README offline and discussion blocks and the custom-team example using only the installed executable. Confirmed the missing-model hint and the dependency blocker. `git diff --check` passed and 62 local links resolved.
