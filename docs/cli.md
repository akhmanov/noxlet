# Noxlet CLI

Run commands in one project root or a subdirectory. `init` operates on the current directory. Use `--help` on any command for its arguments.

## Local control loop

| Invocation | Observable result |
| --- | --- |
| `noxlet init` | Create or validate `noxlet.yaml` and initialize a blank database. |
| `noxlet task <title>` / `noxlet backlog` | Queue work / inspect tasks, dependencies, results and failure codes. |
| `noxlet report --json` | Inspect step outputs, final results and observed usage by worker and model. Missing usage is unknown. |
| `noxlet run` / `noxlet start` | Supervise in foreground / return after background readiness. |
| `noxlet pause` / `noxlet resume` / `noxlet stop` | Suspend admission / reopen admission / drain and stop. |
| `noxlet status` / `noxlet worker list` | Show actual supervisor state, task counts, pending decisions and current workers. |
| `noxlet decisions` / `noxlet decisions show <id>` | List pending questions / inspect context, scope, options and resolution. |
| `noxlet decisions answer <id> <answer>` | Commit one human answer, even while stopped. |
| `noxlet decisions subscribe [--after <seq>]` | Follow decision events until interrupted. |
| `noxlet events --follow [--after <seq>]` | Follow all committed project events. |

`NOXLET_HOME` defaults to `~/.noxlet`. Relative paths resolve from the root. The canonical root path determines the project ID. The current schema is 13. Repeating `init` preserves current state and configuration. Stop older supervisors with their original binary, move obsolete root markers aside and use a fresh `NOXLET_HOME` for a new queue. No schema conversion or automatic reset is available.

Titles and answers must be nonempty single lines without control characters. `decisions discuss d1 "Comment"` adds context without answering. Only the explicit answer reaches the worker. A changed instruction requires fresh guidance; `decisions show` retains previous answers and identifies the requester. A competing or stale answer fails with `decision_conflict`.

## YAML teams

Edit [noxlet.yaml](../examples/team/noxlet.yaml) directly. `roles`, `roles show author`, `workflows` and `workflows show brief` inspect the current file. Restart supervision to reload the team and grants. Queued assignments retain their instructions. A workflow lists 1–16 distinct agent IDs in order. Each step receives earlier outputs; the final output is the task result.

```yaml
autonomy: supervised
max_workers: 2
leader: {role: coordinator}
roles:
  coordinator:
    model: provider/model
    instructions: Plan the work and delegate to the team.
  author:
    model: provider/model
    session: per-task
    instructions: Write for a local audience.
    skills: ["Preserve all quoted numbers."]
agents:
  alice: {role: author, instructions: Keep it short.}
  bob: {role: author, instructions: Edit the draft for clarity.}
workflows:
  brief: [alice, bob]
```

Replace placeholder models. Omitting `leader` selects `coordinator` with built-in guidance if the role is absent. `agents --json` exposes resolved settings. Members inherit a role's model, session policy and inline skill text. Member instructions extend the template. An explicit member model or session replaces the role value. Operator route overrides remain available; use the actual worker list to check execution. The leader defaults to `persistent`, members to `per-task`. `fresh` starts a new session. If the adapter advertises `--session`, the runtime can reuse a matching session ID. Otherwise it sends the durable context to a new session. The leader's `per-task` scope is a goal; standalone triage starts fresh in that mode.

Tools default to `none`. A role requesting `tools: project` also requires the operator to start with `NOXLET_PROFILE=trusted` explicitly. Such workers run at the project root with the platform's tools and permissions. This is not a sandbox. The leader and temporary workers with ad hoc instructions are tool-denied. Noxlet does not create Git branches, run domain checks or grade artifacts.

```sh
noxlet agents
noxlet task --agent alice "Draft a welcome message."
noxlet task --workflow brief "Write a newsletter introduction."
noxlet goals add "Prepare a newsletter" --criteria "Include dates and attendance" --priority 8
noxlet start
noxlet goals --json
# After inspecting the proposed plan and later the submitted result:
noxlet goals approve g1
noxlet report --json
noxlet goals accept g1
```

Plain tasks ask the leader to choose a named agent. Choose at most one of `--agent`, `--role` (a template assignment) or `--workflow` to bypass triage. Goal planning produces up to eight tasks with dependencies. The leader can select a member, a temporary role instance or a one-off instruction. A goal with `--workflow` pins that sequence for all tasks. Higher priorities are considered first among pending plans. Use `goals priority g1 9` to change priority. `goals` shows approval states separately from worker questions in `decisions`.

- `supervised` (default): approve the plan, then accept the leader's assessment.
- `manual`: approve the plan to release the first task, then use `goals approve` for each additional task. Accept the result separately.
- `autonomous`: work proceeds without plan or result approval. Questions still wait for an operator answer.

Use `--autonomy` on `goals add` to override the project default. Finite goals become `accepted`. `--continuous` goals return to `idle`; optionally set `--every-minutes 60` to start another cycle while the supervisor runs. Without an interval, use `goals reopen g1`. `goals stop g1` prevents new admissions, not a forced interruption of an already running call. Reopening retains earlier history. `blocked`, `held` and `gaps` require attention.

## Preferences and guidance

```sh
noxlet config set --model provider/model --workers 3
noxlet config set --role author --model provider/other --workers 1
noxlet config
noxlet worker list --json
noxlet config reset --role author
```

Replace the example models with authorized routes. `config` shows saved project preferences in local operator state. Changes take effect at the next supervisor start. Set one or both fields; `--workers` accepts 1–8. `config reset` clears defaults only. Role settings take precedence over defaults. At each level the matching environment override wins. The global worker limit still caps all roles. Use `worker list` for actual active tasks, generations, models and PIDs. Trust, executable and provider credentials remain separate.

```sh
noxlet message t2 "Use formal French."
noxlet messages t2
noxlet message lead "Prioritize the briefing."
noxlet messages lead --json
```

Use a queued, running or waiting task ID, or `lead`. A message is a single line of up to 2048 bytes. Up to eight notes may wait per target. The latest eight matching task notes accompany future steps of that instruction. A lead note goes into the next naturally scheduled round only. History shows the first claimed generation or round. Capture does not prove that the process ran or acted on the note. Messages do not interrupt a running call, wake a lead, trigger a reply, or resolve a question. Use `decisions answer` for decisions. Message text stays out of the `message.saved` event; it is stored locally and sent in the applicable worker context.

## Worker route

Set these operator environment variables for `run` or `start`. In the trusted project root, for example:

```sh
export NOXLET_TRUSTED_PROJECT="$(pwd -P)"
export NOXLET_OPENCODE="$(command -v opencode)"
export NOXLET_MODEL='provider/model'  # or save a default using noxlet config set --model
```

Trust is scoped to the canonical project root. Project configuration cannot opt into execution. The worker runs as your user, with a fixed PATH and `HOME` set to `<NOXLET_HOME>/projects/<project_id>/worker-home` (default state base: `~/.noxlet`). Provision that isolated home for the selected provider before dispatch. The worker does not inherit credentials from the launching shell. This is trusted local execution, not a sandbox. Keep task titles, answers and evidence free of secrets.

Startup probes `--version` and `run --help` for OpenCode v2 with `--standalone`, `--model` and `--format json`. A fresh process receives the instruction and applicable question/answer pairs. A valid final result and successful process exit are both required. Defaults: one worker, up to three additional question rounds per task, five minutes per run, 1 MiB of JSON output. Raw output and stderr are not written to the event history. `status --json` includes the executable, version, route, `profile`, `blocked_route` and `retry_at` (Unix seconds). Explicit exhaustion of a selected role route suspends project admission across restarts. A numeric `Retry-After` delay in an adapter error header reopens admission automatically at the deadline, rounded up. An early `resume` fails with `provider_backoff`. If the deadline is unknown, check capacity before `resume`. No failed task is automatically retried and no model is switched.

`stop` closes admission, allows one second for completion, then interrupts owned workers. An unconfirmed exit or lost supervisor holds project admission for [reconciliation](#retry-and-reconciliation). A clean restart resumes admission, including after a pause.

The default `NOXLET_PROFILE=no-tools` uses a dedicated directory and an OpenCode tool-deny policy. A reported tool attempt fails the run. `trusted` permits explicitly configured project tools. Other profiles are rejected. The coordinator always uses the restricted directory.

`NOXLET_MAX_WORKERS` overrides the saved default and YAML `max_workers` (1–8). Independent goals can run concurrently. A named member runs one step at a time; the template limit applies across members. Use `NOXLET_AUTHOR_LIMIT` or `NOXLET_AUTHOR_MODEL` for the `author` role. Inspect the active route with `worker list --json`. A model declared on the leader can supply the default route when no operator default is set.

The leader uses a slot for each planning, assessment or triage call. Triage considers up to 16 ready tasks and 64 KiB of input. An idle or rejected round waits for a changed window or explicit `resume`. Inspect `status --json` for the last round, including `lead_input_limit` if the first task exceeds the window. An empty queue with no pending goals uses no model calls.

## Retry and reconciliation

Stop supervision first. A lost owner or unconfirmed process exit blocks dispatch. Inspect `status --json`, `backlog --json` and event history, then verify the process and its effects have stopped. Use the actual generation or round:

```sh
noxlet backlog reconcile t1 --generation 3 --confirm-stopped
noxlet reconcile-lead 2 --confirm-stopped
```

Confirmation marks an attempt interrupted. It does not kill a PID or rerun work. `backlog retry t1` queues failed or interrupted work from its first step, preserving run history. Reopen a held goal to request a new plan.

## Machine output

Operational commands accept `--json`. A successful finite command writes one JSON value to stdout. Stream commands write one complete JSON object per line, flushed promptly. No prompts, ANSI escapes, log lines or decorative banners on machine stdout. Error diagnostics go to stderr; JSON mode emits a structured error there. Exit 0 on success, 1 for an operation failure, 2 for invalid usage. Help and version are informational flags.

Example stream, one project:

```jsonl
{"project_id":"p1","sequence":8,"type":"decision.requested","data":{"decision_id":"d1","task_id":"t1"}}
{"project_id":"p1","sequence":12,"type":"decision.resolved","data":{"decision_id":"d1","task_id":"t1"}}
```

Sequence gaps are normal for a filtered stream. Without `--after`, follow from the committed high-water mark at subscription start. `--after 0` replays available history then follows. After processing event 8, reconnect with `--after 8`. A stale, invalid or unavailable cursor must not silently skip missing history. Use `decisions` for a current snapshot. Never infer approval from a disconnect.
