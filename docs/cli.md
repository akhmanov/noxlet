# Noxlet CLI

Run commands in one project root or a subdirectory. The nearest valid `noxlet.yaml` is enough: inspection returns an empty, stopped queue until the first write. A malformed marker blocks discovery of any parent project. Only `init` creates a starter configuration, in the current directory. Use `--help` on any command for its arguments.

## External operators

Check `noxlet --help` for `guide` before using it on older builds: unknown words can be shorthand messages. On this build use `noxlet send "guide"` to send that literal word.

`noxlet guide` prints the embedded [operator guide](operator-guide.md) as Markdown. `noxlet guide --json` returns the same text in `guide`. Both work without project configuration, Node.js or provider access and create no state.

For repeat use, install the optional [operator skill](../skills/noxlet/SKILL.md) from the **target project's root**. Use the absolute or relative path to the checkout's `skills/` directory, not the whole development tree. With a sibling checkout named `noxlet`:

```sh
npx skills add ../noxlet/skills --list
npx skills add ../noxlet/skills --skill noxlet -a opencode -p
```

`-p` selects project scope. Replace `opencode` with the target host (e.g. `claude-code`), or omit `-a opencode` to let [Skills CLI](https://github.com/vercel-labs/skills) select hosts. It manages installation and its lockfile. With OpenCode the project skill is `.agents/skills/noxlet/SKILL.md`. If the host does not discover it, point the agent directly to `noxlet guide`. For a host that reads `AGENTS.md`, you can add this policy yourself:

```md
When asked to operate the Noxlet team, read `noxlet guide` first.
Inspect existing work before submitting assignments. Use `--json`.
Keep human-reserved decisions pending and verify deliverables independently.
If you are a Noxlet worker, stay within your assigned member role.
```

The host skill is optional guidance for an external operator, not a permission grant. The `noxlet` skill marked `metadata.noxlet-role: operator` is excluded from worker catalogs, including `skills: "*"`. Operator calls made by a person and by an external agent have the same authority. Write down what the human retains; a running supervisor does not answer questions after the operator disconnects.

## Reading the terminal

Use `team` for the roster and `status` for active work, questions and failures. Follow IDs into `task show t1`, `thread show th1` or `decision show d1`. On narrow terminals lists switch from aligned columns to stacked entries. State labels work without color. Set `NO_COLOR` to disable ANSI styling; pipes and `TERM=dumb` use plain text. Use `--verbose` for setting origins, instructions, worker details or individual attempts. `--json` takes precedence for scripts.

Inspection does not initialize project state. The first accepted task, message, thread, decision record or saved preference creates the database automatically. An authorized `start` prepares the queue before probing workers, even if a probe fails. `log -f` and `decision subscribe` may start before the queue exists. Use `--after 0` to include events committed before the listener started.

## Local control loop

| Invocation | Observable result |
| --- | --- |
| `noxlet init` | Create or validate `noxlet.yaml` and initialize or reopen the local queue. |
| `noxlet task <title>` / `noxlet task list` | Queue work / inspect assignments and blockers. |
| `noxlet task show t1` | Inspect one assignment, its result or its failure code. |
| `noxlet report` / `noxlet report --json` | Inspect task results, failed attempts, outstanding child work and usage by member, adapter and model. |
| `noxlet start --foreground` / `noxlet start` | Supervise in foreground / return after background readiness. |
| `noxlet pause` / `noxlet resume` / `noxlet stop` | Suspend admission / reopen admission / drain and stop. |
| `noxlet status` / `noxlet worker list` | Show actual supervisor state, task counts, pending decisions and current workers. |
| `noxlet decision` / `noxlet decision show <id>` | List pending questions / inspect context, scope, options and resolution. |
| `noxlet decision answer <id> <answer>` | Commit one human answer, even while stopped. |
| `noxlet decision subscribe [--after <seq>]` | Follow decision events until interrupted. |
| `noxlet log --follow [--after <seq>]` | Follow all committed project events. |

`NOXLET_HOME` defaults to `~/.noxlet`. Relative paths resolve from the root. The canonical root path determines the project ID. The current schema is 16. Repeating `init` preserves current state and configuration. Stop older supervisors with their original binary before editing configuration and use a fresh `NOXLET_HOME` for a new queue. No schema conversion or automatic reset is available. Replace `agents` with `team`, `--agent` with `--to` and `max_workers` with `limits.concurrency`.

Titles and answers must be nonempty single lines without control characters. `decision discuss d1 "Comment"` adds context without answering. Only the explicit answer reaches the worker. A changed instruction requires fresh guidance; `decision show` retains previous answers and identifies the requester. A competing or stale answer fails with `decision_conflict`.

When upgrading, move process instructions from `leader`, `roles`, `workflows` and `autonomy` into ordinary members or skills. Use `task list` instead of `backlog`, `decision` instead of `decisions`, `log -f` instead of `events --follow`, and `start --foreground` instead of `run`. Recreate recurring work explicitly; old queues are not imported.

## YAML teams

### Start your own team

In an empty directory, save this as `noxlet.yaml`:

```yaml
default_member: writer
team:
  writer: {instructions: Draft a short announcement from the supplied facts.}
  editor: {instructions: Check the draft against the supplied facts.}
```

```sh
noxlet config validate
noxlet team
noxlet status
noxlet task "Announce the free book swap on 17 May at 14:00."
noxlet task --to editor --after t1 "Check the date, time and free entry."
noxlet task list
```

Expect `writer` first and marked as the default recipient, then `t1` for `writer` and `t2` for `editor` blocked by `t1`. Use the actual ID if the queue already contains work. Both assignments stay local until you configure a [worker route](#worker-route) and start supervision. `--after` passes the successful draft to the editor without granting either member delegation rights.

`team` displays the default or sole recipient. With several members and no `default_member`, use `--to` on each assignment. Unknown or ambiguous recipients fail before queuing. `team show writer --json` includes instructions, permissions and execution settings for a new assignment. No model call is needed for routing.

### Member definitions

The smallest team is `team: {author: {instructions: Write clearly}}`. Alternatively, put the instructions in `.noxlet/team/author.md`. The filename supplies the ID. Optional YAML frontmatter between `---` lines can set `description`, `profile`, `adapter`, `model`, `effort`, `session`, `permissions`, `skills` and `tools`. YAML member fields override file fields. An explicit path such as `team: {author: ./writers/brief.md}` must resolve to a Markdown file inside the project and cannot conflict with a discovered file. Files are limited to 32 KiB and resolved instructions to 16 KiB.

```yaml
default_member: author
profiles:
  careful: {adapter: opencode, model: provider/model, effort: high}
team:
  author: {instructions: Write clearly, profile: careful}
  editor: {instructions: Check the facts, model: provider/other}
```

For `opencode`, use an actual `provider/model` without a variant suffix. Member fields override profile settings. `effort` selects the exact OpenCode `#variant`; check the model catalog for supported names. An adapter without variant support fails before launch. The adapter resolves individual variants; no fallback is requested. Model selection does not grant tool access. `report --json` groups observed usage by member and route, with adapter, model and effort shown separately.

### Portable configuration and skills

Run `noxlet config validate` to check files, routes and references offline. `noxlet team --json` includes the resolved team and concurrency, with `origins` for execution fields. `team show <id>` also lists assigned skills and sources. Validation does not probe a model or require a configured fallback. An unresolved model must be supplied before execution.

Named profile fields and `limits.concurrency` merge in order: `$NOXLET_HOME/config.yaml` (default `~/.noxlet/config.yaml`), project `noxlet.yaml`, then `noxlet.local.yaml`. For example, put reusable profiles in the user file:

```yaml
profiles:
  reasoning: {adapter: opencode, model: provider/model-a, effort: high}
  coding: {model: provider/model-b}
```

Then assign them in an untracked `noxlet.local.yaml` for this repository:

```yaml
team:
  nox: {profile: reasoning}
  architect: {profile: reasoning}
  developer: {profile: coding}
  tester: {profile: coding}
  reviewer: {profile: reasoning}
  ux: {profile: reasoning}
  onboarding: {profile: coding}
```

Only the project declares members, instructions and requested tools. A local `team` entry must target an existing member. Selecting a local profile replaces the member's route; local `adapter`, `model` and `effort` override individual values. Saved operator preferences and environment overrides still apply as described below. Keep credentials outside these files.

Noxlet reads `<directory>/<skill>/SKILL.md` frontmatter from `.agents/skills/` and `.noxlet/skills/`. Add project-relative directories with `skills: {paths: [.opencode/skills]}`. User sources require explicit `skills.paths` in the user file; use absolute paths or paths relative to `NOXLET_HOME`. Project skills shadow user names. Conflicting definitions at the same level fail inspection. A skill needs a `name` and `description` in YAML frontmatter. Member `skills` is a list of names, or `"*"` for the whole catalog. The default is empty.

```yaml
skills: {paths: [.opencode/skills]}
team:
  reviewer: {instructions: Review supplied evidence., skills: [noxlet-review]}
  editor: .opencode/agents/editor.md
```

An imported Markdown member uses the same fields as a project member. Native `mode: primary`, `subagent` and `all` are accepted as metadata only. Unsupported frontmatter, including native permission maps, is rejected rather than translated into tool access.

`noxlet task --to reviewer --skill noxlet-review "Review the supplied evidence"` explicitly loads one assigned skill (up to 32 KiB) and pins its instructions at intake. This works even without tools. Members with authorized project tools receive the remaining catalog as descriptions and source paths, with instructions to load relevant skills once and resolve resources beside `SKILL.md`. No scripts run at discovery. Tool-denied members cannot read side files. Skill selection controls the context supplied by Noxlet, not the native tool's own discovery or filesystem permissions.

`status`, `stop`, `pause`, worker inspection, reporting and `task reconcile` can still use the project marker and database when an edited skill or profile fails validation. Fix configuration errors before retrying work.

### Member delegation

```yaml
default_member: author
limits:
  concurrency: 1
  max_runs_per_task: 4
  max_delegation_depth: 1
team:
  author:
    instructions: Delegate checking to the editor. After receiving a result, summarize it.
    permissions: {delegate: [editor]}
  editor:
    instructions: Check the supplied facts and report inconsistencies.
```

Queue a direct task with `noxlet task "Check the attendance figures: 35 registered, 28 attended"`. Members have no delegation rights by default. A direct named member can request a child and yield by returning `{"status":"delegate","to":"editor","title":"Check 35 registered, 28 attended"}`. This works without project tools. The supervisor accepts the request only after a valid terminal response and successful exit. It frees the slot, runs the child, then resumes the parent with recent child results or errors. `task list --json` exposes `parent` and `blocked_by`. A child can ask the operator and continue after restart. A lost attempt requires reconciliation before the parent can resume.

For **independent** work, trusted project workers can use `"$NOXLET_BIN" team` and `"$NOXLET_BIN" task --to editor "Check the figures"` from their inherited environment. The first returns the caller's ID, task and permitted recipients. The second immediately commits a child linked to the active task; repeating the same recipient and title during one attempt returns the existing ID. These commands do not grant approval or supervisor control. Do not copy the temporary caller context into instructions or logs. Same-user project tools remain trusted local execution.

Only recipients allowed at both intake and supervisor startup are eligible. Restart to reload permissions. `max_runs_per_task` (1–1000, default 20) includes direct work, retries, children and resumptions for the whole root request. A wait reserves a call for the parent. `max_delegation_depth` (0–32, default 5) counts edges from the root. Zero disables delegation. Cycles, missing permission and insufficient budgets fail visibly.

## Conversations

`ask` waits up to five minutes for one member's answer. If the supervisor is stopped, the question stays queued and the receipt tells you how to continue:

```text
$ noxlet ask "What is 1 + 1?"
Asked @author · th1 · m1
Supervisor is stopped. Your question is queued.
Start: noxlet start
Conversation: noxlet thread show th1
Wait for reply: noxlet wait m1
```

Start processing and run `noxlet wait m1`. It reads only the reply linked to that question, even after shutdown. Human answers include a `Continue` command with the actual recipient and thread or task. Replace `"..."` with your follow-up. Plain `ask` continues in General with the default recipient. Paused or throttled admission returns a pending receipt for queued work. Interrupting the wait or reaching `wait_timeout` leaves the delivery alone. For `delivery_failed`, inspect the thread and `status` before retrying. Never resubmit just to see the result.

**Script change:** `ask --json` and `wait m1 --json` include `state`, `supervisor`, `blocked` and, on success, `reply.text` and `reply.reply_to`. Check `state` for `done`; queued work is also an accepted submission. Use `ask --no-wait --json` for the immediate receipt. `send` always returns immediately. `doctor`, `setup`, `trust`, `untrust`, `wait` and `chat` are now commands; use `send "doctor"` for literal text.

`noxlet chat @author` starts a dedicated thread on the first question. Enter one question per line and use `/exit` or EOF to finish. If processing cannot continue, the chat returns after the pending turn. Continue later with `ask --thread th2 --to author "..."` using the printed thread ID. Chat is human-only; use `ask` for JSON.

```sh
noxlet thread "Review the brief" --with author,editor
noxlet send --thread th1 "Keep this under 200 words."
noxlet send --thread th1 --to author,editor --key brief-1 "Suggest a title."
noxlet ask --thread th1 --to editor "Which claim needs a source?"
noxlet thread list
noxlet thread show th1
noxlet thread show th1 --json
noxlet task --thread th1 "Use the discussion to draft a brief"
# On a new queue, the preceding messages used x1, x2 and x3.
noxlet send --task t4 "Include attendance."
```

Use returned IDs. A task gets its own thread unless `--thread` attaches it to an existing one. `send --task` without a recipient adds context for that task revision without interrupting or waking the worker. Plain `send` and `ask` use General and the same recipient rules as tasks. `noxlet "Hello"` and `noxlet @editor "Hello"` abbreviate `send`. Use explicit `send` for text matching a command. Messages are single lines up to 4096 bytes. Ordinary messages can also receive replies. Delivery IDs (`xN`) are separate from task IDs (`tN`). Their numeric portions can have gaps.

`thread show` lists recipients from recorded deliveries (`m2 operator -> author, editor: Suggest a title.`), even after completion or subscription changes. Replies identify the original post (`m5 editor [reply to m2]: Try a shorter title.`). Context with no deliveries has no recipient label. Non-completed deliveries still appear below the messages with their ID, member, state and any error. Use `thread show --json` for the structured snapshot, including `reply_to` and delivery records.

`--with` lists participants, not wakeups. `thread subscribe th1 editor` opts a member into operator message events in that thread. Explicit recipients and subscribers are deduplicated. A plain thread post wakes subscribers only. `thread unsubscribe th1 editor` revokes pending subscription-only admission. Questions, task notes, member messages and replies do not broadcast. Thread history is shared context; use separate threads for separate audiences. The last 16 matching messages (up to 32 KiB) and up to four current decision records are available independently of native sessions. `--key` on `send` or `ask` makes identical client submissions replay-safe across restarts. Reusing the key for a different request fails with `message_conflict`.

Allow consultation with `permissions: {communicate: [editor]}`. A task worker may yield with `{"status":"ask","to":"editor","text":"Check this claim"}` or finish with a notification using `status: send`. Only the matching delivery resumes the waiting job; its outcome is supplied separately from recent history. A delivery worker replies with a completed result. It cannot fan out further requests. Trusted task workers can also use `"$NOXLET_BIN" send --to editor "Update"` and `"$NOXLET_BIN" decision add "Use A" --reason "Simpler"` in their own context.

## Tasks and decisions

```sh
noxlet task --require-approval "Prepare a plan"
noxlet decision
noxlet decision answer d1 approve
noxlet task --after t1 --to editor "Check the plan"
noxlet task show t2
noxlet decision add "Use the shorter plan" --task t2 --reason "Fits the deadline" --alternative "Full plan"
noxlet decision list --task t2 --json
noxlet decision show r1
noxlet decision add "Use the full plan" --supersedes r1 --reason "Deadline extended"
```

`decision` lists pending operator questions (`dN`); `decision list` returns recorded choices (`rN`). A record can belong to a task, thread or project. A choice recorded in a reply identifies its delivery (`xN`). Replacements inherit their source and preserve the original. A member can include up to 16 records in a completed result as `decisions: [{title, reason, alternatives}]`. Records and comments never grant permission. `--require-approval` blocks launch until an explicit `approve` for that revision; `reject` is terminal. Without the flag, asking first is a team instruction. New questions still wait for an operator answer.

`--after t1,t2` accepts up to eight distinct earlier tasks. Only successful prerequisites release the assignment and supply results. `task --every-minutes 30 "Check updates"` queues the first task immediately and repeats the assignment on the same thread while supervision runs. A new cycle waits for success and the next due time. `task unschedule t1` cancels future cycles by original ID. Repetition cannot be combined with prerequisites or pre-approval.

`log` returns a finite event snapshot. `log -f` follows new events. Filter with `--thread th1`, `--member editor` (including addressed messages) or `--task t1` (including task notes and decision discussions). No message body or decision rationale appears in the log.

## Reading a report

`report` lists exceptions before the results. For example, `Attention t1: t2 #1 editor failed (worker_exit)` means attempt 1 of `t2` failed under request `t1`. The parent may have completed or the child may since have succeeded. Check current states before deciding whether to retry. An exception is not an instruction to rerun work.

`report --json` reads a single project snapshot:

- `tasks` shows current assignments and results. `attention` lists historical failed, interrupted and uncertain attempts, current unfinished descendants and refusals before claim. A null `generation` denotes current job state rather than a specific attempt. A later successful retry does not remove a prior failure.
- `attempts` identifies `root`, `job` (`tN` or `xN`), `generation`, `member`, `adapter`, `route`, state and error. The array is ordered by job and generation, not elapsed time. `blocked` and `waiting` can be normal handoffs. Generation zero approval placeholders are excluded. `launch_acknowledged: false` is not proof that a process never started; check for `needs_reconciliation`.
- `prompt_bytes` measures the UTF-8 prompt passed to the executable. `resumed` means a native session ID was supplied. Both are null when unavailable, including for earlier schema 16 launch events. These fields do not measure provider context, tool traffic, cached tokens or billing.
- `usage` groups acknowledged launches by member, adapter and route. `requests` groups the same launches by `root`, including descendants, consultation deliveries and retries. A group send shares one root delivery. Tasks connected only by `--after` remain separate requests. Do not add the two views together.
- Each total (`elapsed_ms`, `prompt_bytes`, `input_tokens`, `output_tokens`, `cost`, `steps`, `tool_calls`, `cache_read_tokens`, `cache_write_tokens`) is null if incomplete. `known` gives the subtotal of available values and `measured_runs` gives the number contributing to each subtotal. `6 known (1/2)` means one of two launches reported six, not that both together used six. Zero is a measurement. Elapsed time sums worker durations, not wall time for parallel work.

`runs` counts acknowledged worker launches. `steps` counts OpenCode `step_finish` events and `tool_calls` counts `tool_use` events in a complete stream. A tool event need not mean the tool succeeded. An interrupted or inconsistent stream has unknown counts. Claude Code print mode supplies aggregate usage, so event counts are unknown. Cache reads and writes are token counts, reported separately from input and output. A missing counter on any step makes that launch's corresponding metric unknown. Old schema 16 attempts remain readable with missing fields. Use `report --json` for per-attempt values.

### Rejected worker responses

For new runs the following codes replace `invalid_payload`. Existing history keeps the original code. Check `task show`, `thread show --json` or `report --json` for the affected attempt. The runtime never extracts a result from surrounding prose or automatically repeats a rejected operation.

| Code | What to check |
| --- | --- |
| `payload_json` | Return exactly one JSON document, without Markdown fences, commentary or a second object. |
| `payload_status` | Supply a supported `status`: `completed`, `failed`, `needs_input`, `ask`, `send` or `delegate`. |
| `payload_schema` | Check required fields, types and extra fields. For example, `evidence` must be a string even when the answer is a number. |
| `payload_evidence` | Supply a nonempty result up to 8,192 bytes without control characters other than newline. |
| `payload_decisions` | Check the limit of 16 choices, their titles, reasons and alternatives. |
| `payload_question` | Check the question, optional recommendation and up to 32 nonempty options. |

`invalid_output` refers to the enclosing adapter protocol. A nonzero process exit cannot commit a result. Error codes exclude raw responses and parser diagnostics. Check any external effects before retrying.

To compare handoffs, select the same `root` in `attempts` and count acknowledged launches by member. Compare prompt sizes for equivalent work. For a self-contained assignment, `task --to <member>` avoids the coordinator's initial and return calls. Choose delegation when the additional judgment is useful.

### Choosing a low-overhead handoff

Use the smallest assignment that still supplies the evidence the recipient needs:

| Work | Starting point |
| --- | --- |
| A self-contained question or calculation | Direct `--to` assignment, `tools: none`, default per-task session. Include the facts once. |
| Coordination or design from supplied material | Give the member only the necessary recipients and instructions. Delegate when the next step depends on the previous answer. |
| Implementation or file-based analysis | Request `tools: project` only for members that need it. Name the files and acceptance cases. Offer relevant skill metadata and activate a specific skill when its full instructions are needed. |
| Independent verification or review | Use a separate member and a per-task or fresh session. Supply the candidate, baseline and focused checks. Avoid passing an entire work transcript. |

When the sequence is already known, a caller can submit a dependency instead of paying for a coordinator to delegate and resume:

```sh
noxlet task --to author "Draft two titles for the reading group."
# Replace t1 with the first receipt's ID.
noxlet task --to editor --after t1 "Choose the clearer title and explain why."
```

This takes two submissions. If the editor needs to decide who should be involved or what to do next, let the team coordinate. Use `persistent` for deliberate continuity across tasks, not as a guaranteed cost reduction. Provider cache reads can occur even on a new session. `report` exposes the adapter's input count; it does not add cache reads to that count. See [the controlled OpenCode comparison](../openspec/changes/measure-adapter-overhead/evidence.md) for measurements and limits.

## Preferences

| Question | Command |
| --- | --- |
| Who receives new work? | `noxlet team` |
| Where did one member's settings come from? | `noxlet team show writer --verbose` |
| What is saved in this project's database? | `noxlet config` (also `config show`) |
| What settings win for the next start? | `noxlet team --json` (same snapshot as `config show --effective --json`) |
| What actually ran? | `noxlet report --json` |

For OpenCode, a member environment override wins over the saved member preference, then the member's resolved model. Only members without a model use the fallback (`NOXLET_MODEL`, then the saved project default, then the user default). `team --json` identifies the winning source. For concurrency, `NOXLET_MAX_WORKERS` wins over saved `--workers`, then YAML `limits.concurrency`, then one. Set only the layer you need.

```sh
noxlet config set --model provider/model --workers 3
noxlet config set --member author --model provider/other
noxlet config reset --member author
```

Saved preferences apply on the next supervisor start. Member model overrides apply to OpenCode. `--workers` is a project limit (1–8). `config reset` clears the defaults. Restart to reload team settings. Queued work retains its assignment.

## Worker route

Run `noxlet doctor` for local checks. It lists missing models, executable paths, trust and requested tool access without running adapters or contacting providers. Authentication is **unknown** offline. Use `doctor --verbose` for the worker home. Install OpenCode v2 on `PATH` outside the project. Only absolute directories are searched.

Run `noxlet setup` from a configured project. Select an existing OpenCode connection, sign in separately, choose a model without credentials, configure just this project, or skip. The existing connection path lists providers and models using `opencode models --standalone` in your home. A listing does not prove a saved login. Confirm the provider before copying its accounts. Setup never starts workers or grants trust.

| Goal | Command |
| --- | --- |
| Save only a user fallback | `noxlet setup --user --model provider/model` |
| Also copy that provider's saved OpenCode accounts | `noxlet setup --user --model provider/model --reuse` |
| Sign in separately for the user default | `noxlet setup --user --model provider/model --login provider` (terminal) |
| Remove the user default and reusable source | `noxlet setup --user --reset` |
| Set only this project's fallback | `noxlet setup --model provider/model --json` |
| Sign in for this project only | `noxlet setup --login provider` (terminal) |

There is one user default per `NOXLET_HOME` (normally `~/.noxlet`), outside the project. Setting a new user default replaces the previous choice, including its reusable login. `doctor --json` shows `user_model`, whether `user_connection` applies, and the planned `worker_home`. Project trust remains independent. Explicit `--reuse` authorizes the copy even in JSON mode. Never put a key in a model name or command argument.

OpenCode handles provider-scoped export and import. Noxlet transfers the payload in memory to a private OpenCode home and provisions a separate worker home on the first authorized start for that provider. Other providers keep the project-local home. A separate project login takes precedence for its provider. User plugins, unrelated providers, shell variables and native sessions are not copied. The selected executable path is checked on startup; repeat setup if it changes. Copies are snapshots: after rotating credentials, repeat setup and restart. Reset removes the reusable source, not existing project copies, running sessions or provider-side access. Revoke compromised credentials at the provider.

For custom OpenAI-compatible providers, reuse supports the standard `~/.config/opencode/opencode.json` `provider` entry with `@ai-sdk/openai-compatible`, a plain HTTPS `options.baseURL` and model definitions. Only basic model metadata and supported reasoning effort variants are carried over, not inline keys, headers or plugins. For JSONC, nonstandard paths, custom integrations or additional options, use project-only setup and configure the provider in `.config/opencode/opencode.json` under the project's `worker-home` before signing in.

Interactive `start` offers saved trust, trust once for this launch, or cancel (default). Project tools require a separate grant. `noxlet trust` saves execution permission without tools; `noxlet trust --project-tools` also allows project access for eligible members. `noxlet untrust` clears the saved grant for future starts; run `stop` to end active supervision. Saved trust requires a state directory outside the checkout. Noninteractive and JSON starts never prompt.

For automation, explicit environment overrides take precedence. An incorrect trusted path blocks startup even with saved trust. Replace `provider/model` with an available model ID:

```sh
export NOXLET_TRUSTED_PROJECT="$(pwd -P)"
export NOXLET_OPENCODE="$(command -v opencode)"
export NOXLET_MODEL='provider/model'
noxlet doctor --json
```

`team` verifies the selected routes, not authentication. Return to the [first-result walkthrough](../README.md#supervise-a-trusted-project) to run the queued task. For `missing_model`, set `NOXLET_MODEL` or save the fallback with `noxlet config set --model provider/model`. If startup was refused, correct the settings and run `start` again without adding another task. A failed worker attempt is different: restarting alone will not retry it.

Trust is scoped to the canonical project root. Project configuration cannot opt into execution. The worker runs as your user, with a fixed PATH and `HOME` set to the isolated worker home. This is trusted local execution, not a sandbox. Keep task titles, answers and evidence free of secrets.

Startup probes `--version` and `run --help` for OpenCode v2 with `--standalone`, `--model` and `--format json`. A fresh process receives the instruction and applicable question/answer pairs. A valid final result and successful process exit are both required. Defaults: one worker, up to three additional question rounds per task, five minutes per run, 1 MiB of JSON output. Raw output and stderr are not written to the event history. `status --json` includes the `adapters` map of executables and versions, fallback route, `profile`, `blocked_route` and `retry_at` (Unix seconds). Explicit exhaustion of a selected model route suspends project admission across restarts. A numeric `Retry-After` delay in an adapter error header reopens admission automatically at the deadline, rounded up. An early `resume` fails with `provider_backoff`. If the deadline is unknown, check capacity before `resume`. No failed task is automatically retried and no model is switched.

`stop` closes admission, allows one second for completion, then interrupts owned workers. An unconfirmed exit or lost supervisor holds project admission for [reconciliation](#retry-and-reconciliation). A clean restart resumes admission, including after a pause.

The default `NOXLET_PROFILE=no-tools` uses a dedicated directory and an OpenCode tool-deny policy. A reported tool attempt fails the run. `trusted` permits explicitly configured project tools. Other profiles are rejected.

`NOXLET_MAX_WORKERS` overrides saved and YAML concurrency. Independent members can run concurrently; one member runs one invocation at a time. `NOXLET_AUTHOR_MODEL` overrides a saved member model and pinned OpenCode model. `NOXLET_MODEL` supplies a fallback. Inspect active workers with `worker list --json`. The default session scope is `per-task`. `fresh` disables reuse. `persistent` permits reuse across tasks. Message sessions are scoped to a member and thread. Changing adapter, model, effort, instructions or tool policy changes the scope.

### Claude Code

Use `adapter: claude-code` with an explicit Claude model ID or alias, `tools: none` and optional `effort: low`, `medium` or `high`. Set `NOXLET_CLAUDE_CODE` to the absolute executable path. The optional operator variable `NOXLET_CLAUDE_API_KEY` is forwarded as `ANTHROPIC_API_KEY` only to Claude invocations. `--bare` skips personal OAuth and keychain settings. Noxlet uses `--print --output-format json --strict-mcp-config --tools ""` and checks session identity, result subtype, `is_error` and exit status. Startup probes every configured adapter. No automatic fallback across adapters. Claude is fixture-qualified; live inference has not been verified.

## Retry and reconciliation

Stop supervision first. A lost owner or unconfirmed process exit blocks dispatch. Inspect `status --json`, `task list --json` and event history, then verify the process and its effects have stopped. Use the actual generation. For deliveries get the `xN` ID and generation from `thread show --json`:

```sh
noxlet task reconcile t1 --generation 3 --confirm-stopped
noxlet task reconcile x2 --generation 1 --confirm-stopped
```

Confirmation marks an attempt interrupted. It does not kill a PID or rerun work. `task retry t1` or `task retry x2` queues a failed or interrupted job within the remaining budget, preserving history.

## Machine output

Operational commands accept `--json`. A successful finite command writes one JSON value to stdout. Stream commands write one complete JSON object per line, flushed promptly. No prompts, ANSI escapes, log lines or decorative banners on machine stdout. Error diagnostics go to stderr; JSON mode emits a structured error there. Exit 0 on success, 1 for an operation failure, 2 for invalid usage. Help and version are informational flags.

Example stream, one project:

```jsonl
{"project_id":"p1","sequence":8,"type":"decision.requested","data":{"decision_id":"d1","task_id":"t1"}}
{"project_id":"p1","sequence":12,"type":"decision.resolved","data":{"decision_id":"d1","task_id":"t1"}}
```

Sequence gaps are normal for a filtered stream. Without `--after`, follow from the committed high-water mark at subscription start. `--after 0` replays available history then follows. After processing event 8, reconnect with `--after 8`. A stale, invalid or unavailable cursor must not silently skip missing history. Use `decision` for a current snapshot. Never infer approval from a disconnect.
