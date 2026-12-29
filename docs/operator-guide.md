# Noxlet operator guide

Use this executable from the intended project root. Substitute its actual path for `noxlet` throughout. Run `noxlet <command> --help` for syntax. This guide works offline, before configuration. No skill is required. For repeat use, a host can load the optional `noxlet` operator skill from GitHub via `npx skills add akhmanov/noxlet --skill noxlet -p`.

You are **outside** the team. Establish the requested outcome, permitted actions, spending limits and decisions reserved for the human. An operator command has the same authority whether a human or agent issues it. The CLI does not authenticate a separate human approver. Leave reserved questions pending until the human answers. A worker with `NOXLET_CALLER` must use its member protocol, never remove that context to gain authority.

## 1. Find the right queue

Check for `noxlet.yaml` here and in parent directories. The nearest marker selects the project. If this directory is a new independent project, create its own marker before using project commands; do not accidentally operate a parent team. Keep `NOXLET_HOME` consistent across calls (default `~/.noxlet`, relative paths resolve from the root). A different root or home selects different state.

```sh
noxlet config validate --json
noxlet team --json
noxlet status --json
noxlet task list --json
noxlet decision --json
```

These are offline reads. Existing YAML needs no `init`. Inspect previous tasks, `thread list`, `decision list` and `report` before repeating work. If the project is missing, follow step 2. If configuration is broken, fix it with permission; do not replace existing work. If a database is incompatible, preserve it and ask the owner how to proceed.

## 2. Set up only what is needed

For a new project, use `noxlet init` for a starter team **or** write `noxlet.yaml` yourself. For example, adapt this single-member project to the brief and available model:

```yaml
limits: {concurrency: 1, max_runs_per_task: 3}
team:
  writer:
    instructions: Prepare a concise announcement using only the supplied facts.
    adapter: opencode
    model: provider/model
    tools: none
```

Repeat step 1 after changes. Use `team show writer --json` for effective instructions, permissions and sources. Explicit `--to` wins, then `default_member`, then a sole member. No leader is required. Add members only for distinct responsibilities. Each can select a different adapter, model and optional `effort` (separate from the model ID). Local route overrides go in `noxlet.local.yaml`, e.g. `team: {writer: {model: provider/other}}`. `config set --model provider/model` saves an OpenCode fallback. Restart to reload settings; queued assignments retain their definitions.

Reuse `.noxlet/team/<id>.md` or reference an existing project Markdown definition with `team: {writer: ./agents/writer.md}`. Assign existing `.agents/skills/<name>/SKILL.md` or `.noxlet/skills/` skills with `skills: [name]` on the member. Use `task --skill name` to load one. The operator skill is for the host, not a worker role. Workers return plain text. OpenCode coordinators require `tools: project` and an operator project-tools grant. They use `"$NOXLET_BIN" whoami` and `"$NOXLET_BIN" --help` inside their attempt. Member handoffs require explicit `permissions: {delegate: [editor], communicate: [editor]}` and a defined `editor`. The root run budget includes children and resumptions; concurrency is a separate limit.

## 3. Prepare execution

Queuing alone does not require credentials. Use `noxlet doctor --json` for offline checks. Check `user_model`, `user_connection` and `team --json` before overriding existing settings. Before starting, confirm the user trusts this directory, the executable and the intended calls. The user can run `noxlet setup` once to select a reusable connection and review trust interactively at `start`. Do not copy saved accounts with `--reuse` or grant persistent trust without explicit authorization. For a single authorized automated start with OpenCode v2, set the following **in the environment of `start`**. Shell exports may not survive separate tool calls.

```sh
export NOXLET_TRUSTED_PROJECT="$(pwd -P)"
export NOXLET_OPENCODE="$(command -v opencode)"
```

`NOXLET_OPENCODE` must be the absolute executable path. For a supplied offline OpenCode-compatible adapter, use its absolute path **instead** and its specified model; no provider login is needed for a fixture. For a real provider, use an authorized model from the team or set `NOXLET_MODEL=provider/model` as an exported fallback. Validation does not prove authentication.

Workers have an isolated HOME. For an explicitly shared provider, the first trusted start provisions a separate project copy. For project-only connections the home is `${NOXLET_HOME:-$HOME/.noxlet}/projects/<project_id>/worker-home` (get `project_id` from `status --json`). For a custom provider configure its endpoint and model under that home's `.config/opencode/opencode.json`. If login is needed, have the user authenticate there. Example with `worker_home` set to the resolved path and `provider` replaced by the provider ID:

```sh
mkdir -p "$worker_home"
env -i HOME="$worker_home" PATH="$PATH" TERM="${TERM:-dumb}" "$NOXLET_OPENCODE" auth login --standalone provider
```

Keep credentials out of instructions, messages, logs and reports. The default `NOXLET_PROFILE=no-tools` is for supplied material. Project access requires **both** `tools: project` on the OpenCode member and `NOXLET_PROFILE=trusted` at startup. Project tools run as the local user, not in a sandbox. For Claude Code use `adapter: claude-code`, an explicit model, `tools: none` and an absolute `NOXLET_CLAUDE_CODE`; bare mode uses operator-provided `NOXLET_CLAUDE_API_KEY` rather than a personal login. Startup probes every configured adapter.

## 4. Delegate once and follow through

Use actual member and returned IDs in place of examples. Give the worker inputs, constraints and acceptance criteria. Check `status` before submission: a running supervisor can dispatch immediately. **Starting or resuming admits all eligible project work**, including queued message deliveries. Inspect unrelated work and confirm scope first.

```sh
noxlet task --to writer "Announce the free book swap on 17 May at 14:00 in one sentence." --json
noxlet start --json
noxlet task show t1 --json
noxlet report --json
```

Start only if stopped and authorized. `ready` confirms startup, not completion. Track the receipt's `id` and `thread`. A second `task` creates new work. If a response was lost, inspect the queue first. Use `task --after t1 --to editor "Verify the date and time"` for a dependent assignment, or `task --require-approval` to hold launch for an explicit decision.

- **Inspect:** use `status`, `worker list`, `task show t1` and `log --task t1` with `--json`. For long jobs, return a checkpoint or use a bounded wait. `log -f --after 0 --json` streams newline-delimited events; resume after the last processed sequence for this project. A detached supervisor continues after the operator leaves. It does not replace the operator.
- **Discuss:** `send --to writer --key brief-1 "..."` queues a delivery; reuse a key only for the same submission. `ask --to writer "..."` waits up to five minutes when processing is active. Use `ask --no-wait` for immediate intake and `wait m1 --json` for the same question later. Check `state` and `reply.text`. Inspect messages, reply links and delivery states via `thread show th1`. A message is not a task. An unaddressed `send --task t1 "..."` adds context without waking a worker.
- **Waiting:** inspect `decision --json` then `decision show d1 --json`. Relay the ID, task, question, options and recommendation when outside your authority. For an authorized answer use `decision answer d1 "..."`; approval gates accept only `approve` or `reject`. On conflicts reread the current question. `decision list` shows recorded choices (`rN`), not pending questions (`dN`). Records and comments do not authorize execution.
- **Blocked or failed:** inspect `blocked_by`, child tasks, deliveries and report attempts. Fix missing settings before restarting; do not resubmit. Respect `blocked_route` and `retry_at`. `pause` prevents new launches; `resume` reopens admission. `stop` affects the whole project and can interrupt workers. Only stop a supervisor you are authorized to manage.
- **Delegated recovery:** inspect `cycle show c1 --json` with the actual series ID. A `recovering` parent can still act. Check `operator_required`, `unsettled` and `pending_decisions` before intervening. A linked replacement needs explicit acceptance. The original failed attempt stays in `report` even after settlement. Never infer permission to repeat a write from a failure code.
- **Recovery:** while stopped, `task retry t1` can requeue failed or interrupted work within budget after checking prior effects. For `needs_reconciliation`, independently verify the old process and effects have stopped before using `task reconcile t1 --generation N --confirm-stopped` with the actual generation. This does not kill or rerun anything. For deliveries use the `xN` ID and generation from `thread show`.
- **Done:** verify the deliverable against the brief and actual artifacts. `task show t1 --json` calls the output `evidence`; `report --json` calls it `result` in the matching `tasks` entry. Check the report for child failures, `attempts`, `usage` and `requests`. Missing usage is unknown, not zero. Return verified results, IDs, outstanding work, costs where measured and final supervisor state. If asked to shut down, use `stop --json` and verify `status --json`.

Use `--json` for automation: finite success writes one value to stdout. Failures write `error.code` and `error.message` to stderr (exit 1 for operation errors, 2 for usage). Use explicit `send` for message text matching command names.
