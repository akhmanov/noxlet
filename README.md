# Noxlet

[![Check and build](https://github.com/akhmanov/noxlet/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/akhmanov/noxlet/actions/workflows/build.yml)

Noxlet is a local, terminal-first orchestrator for AI workers. The goal: queue work, close the terminal, then come back to results and a short list of decisions only you can make.

Define members in `noxlet.yaml` or `.noxlet/team/*.md`. Assign work directly or choose a default recipient. Noxlet schedules work, preserves operator answers and passes results between members. The team chooses how to work and assess quality. The [acceptance tests](tests/control_loop.rs) use a deterministic local executable.

**[Download the latest release](https://github.com/akhmanov/noxlet/releases/latest)** for Apple Silicon, Linux x86-64 or Linux ARM64. [Verify and install the archive](docs/install.md#verify-and-install) or use Homebrew below.

**Development checkout (schema 20):** the commands below for [worker workspaces](docs/cli.md#worker-workspaces), member timeouts and inspected timeout resolution are newer than v0.2.0. Use a fresh `NOXLET_HOME` or [upgrade a stopped copy of a schema 19 queue](docs/install.md#development-queue-upgrade). Keep the previous binary, configuration and backup together.

For a company trial, run the development CLI in the company root. Select the disposable checkout with `--workspace`, then use `noxlet status --watch` in the company project. `noxlet --version --verbose` identifies the executable and schema. [Observe and recover work](docs/cli.md#observe-the-company).

## Install with Homebrew

The [Noxlet tap](https://github.com/akhmanov/homebrew-tap) downloads one prebuilt archive (about 3 MB) for your platform. No Rust toolchain is required.

```sh
brew install akhmanov/tap/noxlet
noxlet --version
```

Try the [offline queue](#try-the-offline-queue) or run `noxlet guide`. Update with `brew upgrade akhmanov/tap/noxlet`. [Switching from `--HEAD` or a manual installation?](docs/install.md#homebrew)

## Install from source

On macOS or Linux, install the current `main` branch directly from GitHub with stable Rust, Cargo and a C compiler with headers for bundled SQLite. The first build downloads dependencies. No administrator privileges, `just`, OpenSpec or provider account are needed for offline use.

```sh
cargo install --locked --git https://github.com/akhmanov/noxlet.git --root "$HOME/.local" noxlet
export PATH="$HOME/.local/bin:$PATH"
noxlet --version
```

Already in a checkout? Use `cargo install --locked --path . --root "$HOME/.local"` or try `cargo build --locked` and `export PATH="$PWD/target/debug:$PATH"` without installing. For development tools, a checkout-local toolchain and `just check`, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Ask your first question

In a new directory, with OpenCode v2 on `PATH` and a model you can use:

```sh
noxlet init                 # skip if you already have noxlet.yaml
noxlet doctor               # offline checks, no worker calls
noxlet setup                # once: choose a user default or project-only login
noxlet start                # review trust; runs all eligible work
noxlet ask "What is 1 + 1?"
noxlet chat @author         # starter team; /exit ends the chat
noxlet stop
```

**Already using OpenCode?** In `noxlet setup`, choose the existing connection, then a provider and model. Confirm copying that provider's saved accounts for trusted projects. Alternatively, sign in separately or save just the model. In your next project using the same Noxlet home, `noxlet init`, `noxlet start` and `noxlet ask "1+1=?"` are enough once the provider is configured. Each project still needs its own trust decision. See [connection scope and reset](docs/cli.md#worker-route).

**Without an interactive terminal:** use `noxlet setup --model provider/model` for a project fallback if no user default applies. Review the project and run `noxlet trust` before `noxlet start`. If the provider requires a separate project login, complete it in a terminal first with `noxlet setup --login PROVIDER`. Skip `chat` when there is no input: it exits at EOF without sending a message. Use `ask` for each follow-up instead.

`ask` waits for the reply. To follow up, repeat `ask` for the default member in General or use the printed `Continue` command to keep the exact recipient and discussion. If you asked before starting, run `noxlet start` and then `noxlet wait m1` with the printed ID. Do not send the question twice. Use `ask --no-wait` for an immediate receipt or `send` for an asynchronous message. See [conversations](docs/cli.md#conversations).

## Delegate operation to an AI agent

Give an external agent shell access to the binary in the intended project. Check that `noxlet --help` lists `guide`. Then try this prompt:

> Act as my external Noxlet operator. Read `noxlet guide`, inspect this project and any existing work, and propose the smallest suitable team for my brief. Ask me before starting workers. Leave publication decisions to me. Verify the result independently and report task IDs, usage and open questions.

Add your actual brief, budget and permissions. If the binary is not on `PATH`, provide its absolute path. The [operator guide](docs/operator-guide.md) is built into the executable. No source checkout is required.

Optional: from your target project, install just the [operator skill](skills/noxlet/SKILL.md) with [Skills CLI](https://github.com/vercel-labs/skills). For OpenCode:

```sh
npx skills add akhmanov/noxlet --skill noxlet -a opencode -p
```

See [host integration](docs/cli.md#external-operators) for other hosts and a short `AGENTS.md` example. The agent operates the CLI from outside the team; it does not need a member entry.

## Try the offline queue

With `noxlet` on `PATH`, run this in the same shell to create a disposable project. The queue stays inside the demo directory.

```sh
demo=$(mktemp -d "${TMPDIR:-/tmp}/noxlet-demo.XXXXXXXX") &&
mkdir "$demo/project" &&
cd "$demo/project" &&
export NOXLET_HOME="$demo/state" &&
noxlet init --json &&
noxlet team &&
noxlet task "Return just the sum of 18 and 19 as digits." &&
noxlet task list &&
noxlet status --json &&
noxlet worker list
```

Expect `author` and `editor` in the [starter team](examples/team/noxlet.yaml). An `unresolved` model is normal offline. The receipt and `task list` should both show `t1` queued for `author`. `status` should show a stopped supervisor and `worker list` should say `No active workers.` Queuing a task does not run it.

Continue in this shell for the next example. For a permanent project, use a shell with `noxlet` on `PATH` and no demo `NOXLET_HOME`. [Define your own team](docs/cli.md#start-your-own-team) or run `noxlet init` in an empty directory for the starter.

**Already have `noxlet.yaml`?** Skip `init`. Run `noxlet team` and `noxlet status` anywhere under the project root. Inspection shows an empty, stopped queue without creating a database. Your first submission creates the queue. Use `--verbose` for details or `--json` for scripts.

**Upgrading to 0.2.0 (schema 19):** stop older supervisors with their original binary before upgrading. Keep the old state and select a fresh `NOXLET_HOME`. Incompatible databases are refused, never migrated or reset. See [upgrade and rollback](docs/install.md#upgrading-from-010) and [member CLI changes](docs/cli.md#member-delegation).

For a time-limited objective with a shared launch allowance, see [bounded cycles](docs/cli.md#bounded-cycles). A coordinator can choose the next assignment, defer a review or finish early. Local reports do not consume worker launches.

State lives under `~/.noxlet/projects/<project_id>/` by default. Set `NOXLET_HOME` to override `~/.noxlet`; relative values resolve from the project root. The ID is derived from the canonical root path, so moving a project selects a different database. Repeating `init` at the same path keeps its queue.

## Supervise a trusted project

This optional step uses a real model. In the same disposable project, check that `noxlet task list` shows only `t1` queued and `noxlet status --json` shows no queued deliveries. `start` admits **all eligible work**. If you already tried the group example, use a fresh demo instead.

Follow the [OpenCode setup](docs/cli.md#worker-route) with `noxlet doctor` and `noxlet setup`. Then run:

```sh
noxlet start && noxlet status --json
noxlet task show t1 --json
```

`start` confirms supervisor readiness. While `t1` is `queued` or `running`, repeat **only** `noxlet task show t1 --json`. Check `noxlet status --json` if progress stalls.

- `done`: verify `evidence` is `"37"`. A different answer means the check failed even though the worker finished. Inspect `noxlet report` before submitting more work.
- `waiting`: run `noxlet decision`, inspect the question with `noxlet decision show d1` (use the actual ID), then `noxlet decision answer d1 "your answer"` and check `t1` again.
- `failed`, `interrupted` or `needs_reconciliation`: inspect `noxlet report` and follow [recovery](docs/cli.md#retry-and-reconciliation) before retrying.

Once the task has finished, stop the supervisor and confirm there are no active workers. Stopping while a worker is still running can interrupt it.

```sh
noxlet stop
noxlet status
noxlet worker list
```

## Manage one team

Try this optional offline example with the supervisor stopped. The starter task and the welcome task each create a discussion, so `Newsletter` is `th3` in this example. In an existing project, substitute the ID printed by `noxlet thread`.

```sh
noxlet team show author
noxlet task --to author "Welcome new members of our reading group."
noxlet thread "Newsletter" --with author,editor
noxlet send --thread th3 "35 registered, 28 attended."
noxlet ask --thread th3 --to editor "Which detail is missing?"
noxlet thread show th3
noxlet task --thread th3 --to author "Draft the newsletter."
noxlet task list
```

See [YAML teams](docs/cli.md#yaml-teams) for profiles and Markdown definitions, and [member conversations](docs/cli.md#conversations) for more examples.

For a complete two-member example, [draft and edit a public notice](examples/editorial/README.md). The editor receives the writer's draft automatically after the first task succeeds.

## Inspect Noxlet's own team

The checkout is itself a [Noxlet project](noxlet.yaml). Its [members](.noxlet/team/) use a [shared developer role](.noxlet/roles/developer.md) and skills from `.noxlet/skills/`, `.agents/skills/` and `.opencode/skills/`. From the repository root, no initialization or provider access is needed for inspection:

```sh
just run config validate
just run team
just run status
just run team show reviewer
just run team --json
```

This checkout uses a [thirteen-member company](.noxlet/company/CHARTER.md), separate from the `init` starter team. Unaddressed tasks go to `ceo`. The four leads request project tools and project-wide inspection. They can inspect work and coordinate using the [member CLI](docs/cli.md#member-delegation). CPO delegates research; CTO delegates engineering. Project tools require a separate operator grant. Start with one slot and 13 runs per root including resumptions. See [local route migration](docs/cli.md#portable-configuration-and-skills) and the [operator runbook](skills/company-operator/SKILL.md).

For a first-use review, provide a disposable candidate, compiled binary, scratch directory and local fixture. Give `ux` the goal without instructions on how to reach it. Ask `onboarding` to independently replay the published steps and verify recovery. For example, in the candidate:

```sh
noxlet task --to ux "Find out how to get an answer from a teammate. Report the first confusing step."
noxlet task --to onboarding "Try the README first question from a clean home. Verify one answer after a stopped start."
```

Choose your own models in `noxlet.local.yaml` or a user profile. See [portable configuration and skills](docs/cli.md#portable-configuration-and-skills) and [the isolated trial setup](ROADMAP.md#first-team-trial).

## Follow ongoing work

Use `noxlet log --follow --after 0 --json` in a second terminal to follow the history. A question frees the worker slot for independent work. Its answer requeues only the affected task. Completed work is not replayed. An ambiguous run blocks further dispatch for the project and is reported as `needs_reconciliation`.

Use `noxlet report` for results and failed attempts, including failures under a completed parent. [The JSON report](docs/cli.md#reading-a-report) breaks down model steps, tool calls, cache activity and token usage by attempt, member route and request. See [recovery](docs/cli.md#retry-and-reconciliation) before retrying interrupted work.

| Question | Read |
| --- | --- |
| What does Noxlet do? | [Product and terms](PRODUCT.md) · [Delivery sequence](ROADMAP.md) |
| What must a client observe? | [CLI contract](docs/cli.md) · [OpenSpec change index](openspec/README.md) |
| How is it built? | [Architecture](ARCHITECTURE.md) · [Test policy](TESTS.md) · [Review](REVIEW.md) |
| Where should a coding agent start? | [Agent instructions](AGENTS.md) |

## License

Noxlet is available under the [MIT License](LICENSE). Third-party components retain their own terms. Local binary archives include their notices in `THIRD-PARTY.txt`.
