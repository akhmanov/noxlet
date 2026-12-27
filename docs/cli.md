# CLI design target

See `noxlet --help` for implemented commands. This document fixes the intended public vocabulary; only flags listed in an accepted change are implementation scope.

The first local loop below is implemented. The worker protocol is tested with fixtures. A live two-task walkthrough passed with OpenCode 2.5.1 and `niner/cx/gpt-6-luna` on macOS. Live throttling and crash recovery were not exercised against the provider. The later surfaces are planned.

## First local loop

| Invocation | Observable result |
| --- | --- |
| `noxlet init` | Create or recognize the local root; never overwrite existing configuration. |
| `noxlet backlog add [--workflow <name>] <title>` / `noxlet backlog` | Queue and inspect local work, including blocked tasks. |
| `noxlet run` / `noxlet start` | Supervise in foreground / return after background readiness. |
| `noxlet pause` / `noxlet resume` / `noxlet stop` | Suspend admission / reopen admission / drain and stop. |
| `noxlet status` / `noxlet worker list` | Show actual supervisor state, task counts, pending decisions and current workers. |
| `noxlet decisions` / `noxlet decisions show <id>` | List pending questions / inspect context, scope, options and resolution. |
| `noxlet decisions answer <id> <answer>` | Commit one human answer, even while stopped. |
| `noxlet decisions subscribe [--after <seq>]` | Follow decision events until interrupted. |
| `noxlet events --follow [--after <seq>]` | Follow all committed project events. |

Stop the supervisor and run `init` at the project root to upgrade an earlier queue to schema 6. Read commands never initialize or upgrade a project. Titles and answers must be nonempty single lines without control characters. `backlog` includes completion evidence or a failure code. The task title is the protected instruction. A changed instruction requires fresh guidance; `decisions show` retains previous answers and identifies the requester. Only one terminal can resolve a pending decision. A competing or stale answer fails with `decision_conflict`.

### Worker route

Set these operator environment variables for `run` or `start`. In the trusted project root, for example:

```sh
export NOXLET_TRUSTED_PROJECT="$(pwd -P)"
export NOXLET_OPENCODE="$(command -v opencode)"
export NOXLET_MODEL='provider/model'  # replace with your explicitly selected model
```

Trust is scoped to the canonical project root. Project TOML cannot opt into execution. The worker runs as your user, with a fixed PATH and `HOME` set to `<NOXLET_HOME>/projects/<project_id>/worker-home` (default state base: `~/.noxlet`). Provision that isolated home for the selected provider before dispatch. The worker does not inherit credentials from the launching shell. This is trusted local execution, not a sandbox. Keep task titles, answers and evidence free of secrets.

Startup probes `--version` and `run --help` for OpenCode v2 with `--standalone`, `--model` and `--format json`. A fresh process receives the instruction and applicable question/answer pairs. A valid final result and successful process exit are both required. Limits: one worker, four attempts per task, five minutes per run, 1 MiB of JSON output. Raw output and stderr are not written to the event history. `status --json` includes the executable, version, route, `profile`, `blocked_route` and `retry_at` (Unix seconds). Explicit exhaustion stops admission on that route across restarts. A numeric `Retry-After` delay in an adapter error header reopens admission automatically at the deadline, rounded up. An early `resume` fails with `provider_backoff`. If the deadline is unknown, check capacity before `resume`. No failed task is automatically retried and no model is switched.

`stop` closes admission, allows one second for completion, then interrupts the owned child. An unconfirmed exit or lost supervisor holds the workspace for reconciliation. Inspect `status`, `backlog` and the event history; the first loop has no automatic retry or command to release ambiguous work. A clean restart resumes admission, including after a pause.

### Lead mode

By default, the supervisor dispatches local work in queue order. With the worker route above configured, opt in per supervisor invocation:

```sh
NOXLET_LEAD=1 noxlet start   # or NOXLET_LEAD=1 noxlet run
noxlet status --json
noxlet worker list
noxlet decisions
```

The lead shares the single worker slot and model route. One extra model request ranks up to 16 ready tasks (64 KiB of input) by impact, confidence and effort. The lead can choose one analyst or reviewer, ask a human about one task, or defer the window. An analyst investigates; a reviewer checks risks and missing evidence. These are analysis instructions, not separate system accounts. A lead question consumes one of the four task attempts, leaving at least one attempt for a specialist. Answers accompany the current instruction on subsequent rounds.

`status --json` includes `lead.enabled` for the latest supervisor and the last round's state, role, task and public reason. `lead.delegated`, `lead.asked`, `lead.idle` and `lead.rejected` are recorded in the event stream. No calls are made for an empty queue. An idle or rejected round waits for a changed window or explicit `resume`, even across restart. Work beyond the first window cannot displace deferred tasks. If `lead_input_limit` is reported, shorten the input or restart in FIFO mode. `resume` also clears a provider block, so check capacity first.

The lead works in the dedicated state directory `lead/` with an OpenCode tool-deny policy. Conflicting local policy files prevent startup. Use a trusted OpenCode installation, state directory and worker home; this is not process isolation. A lost lead holds dispatch in both modes. The lead does not create tasks, approve its own requests or select another model. The live FIFO walkthrough did not exercise lead mode.

### Reviewed workflows

Declare an analysis workflow in `noxlet.toml`:

```toml
[workflows.checked]
steps = ["analyst", "reviewer"]
max_rework = 1
```

```sh
noxlet backlog add --workflow checked "Check recovery after an interrupted migration"
noxlet backlog --json
```

Names use ASCII letters, digits, underscores or hyphens. Analysis workflows require the two steps above in order. Both fields are required. Set `max_rework` to `0` to fail on the first correction request or `1` to allow one correction followed by fresh review. Invalid selections fail with `invalid_workflow`. The queue pins the selected definition; later TOML edits affect new tasks only. Omitting the flag keeps single-step execution.

The lead can prioritize a reviewed task, but cannot skip the analyst. Once started, the runtime schedules each continuation before new triage. The reviewer receives the draft and applicable answers in a fresh session on the same route. A correction sends the draft and feedback back to an analyst. A question pauses the current step until answered. Review and rework use extra calls within the four-attempt task cap, including questions. If the remaining steps cannot fit, the task fails with `attempt_limit`; excess correction requests return `rework_limit`.

Inspect `workflow.step`, `reworks`, `feedback`, `draft` and `review` in `backlog --json`. A draft is provisional. Only explicit approval publishes it as `evidence` with state `done`. Follow `workflow.review_requested`, `workflow.rework` and `workflow.approved` in the event stream. Review validates analysis, not permission to change files or ship. This path has been tested with fixture processes, not a live model.

### Engineering workflows

Use a trusted Git root with at least one commit (an empty initial commit is sufficient). Configure the [worker route](#worker-route) and declare the checks in `noxlet.toml`:

```toml
[workflows.development]
steps = ["developer", "reviewer"]
max_rework = 2

[workflows.development.checks]
commands = ["python3 -B -m unittest -v test_slotcheck"]
```

```sh
noxlet backlog add --workflow development "Create slotcheck.py and test_slotcheck.py for a meeting finder"
NOXLET_PROFILE=engineering NOXLET_LEAD=1 noxlet start
noxlet worker list
noxlet report --json
# After delivery, use the actual branch shown by report:
git show noxlet/t1
```

`NOXLET_LEAD=1` is optional. Only `NOXLET_PROFILE=engineering` admits developer tasks; otherwise they stay queued. Missions cannot select this workflow. The developer gets a detached worktree based on committed HEAD and an OpenCode policy denying shell, external directory access, subagents and web tools. Native file tools require a compatible worker configuration. The runtime executes the trusted check commands itself, including any project code they invoke. The profile is not a sandbox.

Select 1–8 commands, each up to 1024 bytes. Arguments are whitespace-separated, with no shell expansion, quoting or pipelines. Use an executable script for complex checks. The check environment has a fixed system PATH, a local HOME and `CI=1`. Each command has a 120-second limit. Check commands should not change versioned files or create unignored artifacts. Failure feedback identifies the command and exit status; raw output is discarded. `max_rework` (0–3) is shared by failed checks and reviewer corrections. Each correction reruns checks. The total attempt limit for development is `4 + 2 * max_rework`, including questions.

Review uses a fresh, tool-denied session with the change summary, check receipts and full Git diff, including new nonignored files. Empty, binary and oversized diffs (over 48 KiB) fail. Keep secrets out of the candidate. A changed tree invalidates acceptance. `report` lists engineering tasks, latest checks, feedback, review, base, retained worktree and delivery details. `committed` means a new local `noxlet/t<id>` branch was created at the approved tree. The original checkout stays on its current branch. A `pending` delivery can indicate a ref collision or a lost acknowledgement: inspect the recorded commit and ref before reconciliation. No push or merge is performed.

### Goals and missions

```sh
noxlet goals add "Reduce failed uploads" --criteria "Identify three failure cases"
noxlet goals
noxlet missions add g1 --workflow checked --budget 3
noxlet missions --json
NOXLET_LEAD=1 noxlet start
noxlet decisions discuss d1 "Consider how cancellation affects partial writes"
noxlet decisions show d1
noxlet decisions answer d1 "Keep the original destination"
```

Use the actual IDs printed by the CLI. `discuss` appends an operator comment to a pending question, even offline. It does not call a model or authorize execution. Only the explicit answer reaches the worker. `decisions subscribe` includes `decision.discussed` notifications.

Discovery requires lead mode, a goal, a pinned workflow and a lifetime budget of 1–10 searches. It uses the shared slot when no tasks are queued. A search receives the goal, criteria and up to 32 recent task titles (160 characters each) and states. It proposes at most one self-contained analysis task, optionally with a blocking question, or returns idle. Titles are checked against the entire local backlog ignoring case and whitespace differences. This is not semantic matching or a scan of repository files. A proposal is admitted automatically; inspect `mission_id` in `backlog --json`.

The budget counts discovery attempts, not total model requests or money. A pre-dispatch mission question leaves all four specialist attempts available. Completion schedules the next search if budget remains. Throttled discovery can resume within budget after the route reopens. Empty and duplicate results wait until `noxlet missions wake m1`. `noxlet missions disable m1` permanently stops discovery and discards a pending proposal, without deleting tasks already admitted. Check `remaining`, `ready`, `last_result` and `reason` in `missions --json`.

### Execution profiles

Set `NOXLET_PROFILE` on `start` or `run`. Unknown profiles fail closed.

| Profile | Enforcement |
| --- | --- |
| `trusted` (default) | Ordinary tasks use the trusted project directory. |
| `deny` | Reject startup before probing or launching the provider. Offline commands still work. |
| `no-tools` | Use a separate working directory and an OpenCode tool-deny policy. A reported tool attempt fails the run. This restriction follows the task across restarts. |
| `worktree` | For ordinary tasks, require a Git root and pin a detached checkout of the committed HEAD under the project state directory. Reuse requires the same clean, detached revision and repository. Conflicts fail with `workspace_conflict`. Checkouts are retained; human edits are never cleaned automatically. |
| `engineering` | Authorize explicitly queued development workflows, their pinned check commands and local delivery branches. Other tasks keep their ordinary trusted or restricted behavior. |

Lead, discovery and mission-created tasks always use the no-tools area. Permissions rely on a trusted OpenCode installation, configuration and host. Worktrees isolate checkout contents, not OS permissions. The bounded autonomy walkthrough uses fixture processes; the earlier live FIFO test does not qualify these new paths.

### Machine output

Operational commands accept `--json`. A successful finite command writes one JSON value to stdout. Stream commands write one complete JSON object per line, flushed promptly. No prompts, ANSI escapes, log lines or decorative banners on machine stdout. Error diagnostics go to stderr; JSON mode emits a structured error there. Exit 0 on success, 1 for an operation failure, 2 for invalid usage. Help and version are informational flags.

Example stream, one project:

```jsonl
{"project_id":"p1","sequence":8,"type":"decision.requested","data":{"decision_id":"d1","task_id":"t1"}}
{"project_id":"p1","sequence":12,"type":"decision.resolved","data":{"decision_id":"d1","task_id":"t1"}}
```

Sequence gaps are normal for a filtered stream. Without `--after`, follow from the committed high-water mark at subscription start. `--after 0` replays available history then follows. After processing event 8, reconnect with `--after 8`. A stale, invalid or unavailable cursor must not silently skip missing history. Use `decisions` for a current snapshot. Never infer approval from a disconnect.

### Later surfaces

- `decisions approve|reject|defer`, `chat`, `worker attach|message|stop|logs`: use adapter capabilities, explicitly acknowledge deferred delivery.
- `history`, `usage`, `resources`: inspect why work was selected, effects and consumption; unknown values remain unknown.
- `projects`, `-p <project>`, `status --all`, `decisions subscribe --all`: qualify project-local IDs and cursors. No implicit cross-project writes.
