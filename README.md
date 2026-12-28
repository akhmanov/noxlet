# Noxlet

Noxlet is a local, terminal-first orchestrator for AI workers. The goal: queue work, close the terminal, then come back to results and a short list of decisions only you can make.

One YAML file describes a project, its internal leader and its team. Noxlet schedules work, preserves decisions and passes results between agents. The agents choose how to do the work and assess its quality. The [acceptance tests](tests/control_loop.rs) use a deterministic local executable. No package is published.

## Develop locally

Use macOS or Linux, Rust stable with rustfmt and Clippy, `just`, and the OpenSpec CLI (initialized with 1.3.1). OpenCode is optional for development. The checks do not require a provider account.

```sh
just run --help
just run --version
just check
openspec status --change remove-legacy-runtime
```

`just` uses the normal Rust installation unless `.tools/cargo/bin/cargo` exists in the checkout. For setup, worktrees and the exact checks, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Try the offline queue

Build with `just run --help`. From a directory you want to initialize, run the binary at `target/debug/noxlet` in the checkout (shown as `noxlet` below):

```sh
noxlet init
noxlet task "Check whether the migration plan covers interrupted writes"
noxlet backlog
noxlet status --json
noxlet worker list
```


`init` creates [noxlet.yaml](examples/team/noxlet.yaml) with one coordinator, two team members and an example workflow. Edit the file to define your team. Other commands use the nearest project root.

**Breaking change:** stop an older supervisor with its original binary. Move any `noxlet.toml` aside and select a fresh `NOXLET_HOME` before initializing the YAML project. Incompatible databases are refused, never migrated or reset.

State lives under `~/.noxlet/projects/<project_id>/` by default. Set `NOXLET_HOME` to override `~/.noxlet`; relative values resolve from the project root. The ID is derived from the canonical root path, so moving a project selects a different database. Repeating `init` at the same path keeps its queue.

## Manage one team

```sh
noxlet agents
noxlet task --agent author "Welcome new members of our reading group."
noxlet task --workflow brief "Summarize: 35 registered and 28 attended."
noxlet goals add "Prepare a newsletter" --criteria "Include attendance and next steps"
noxlet goals --json
noxlet backlog
```

These commands work offline. After configuring the [worker route](docs/cli.md#worker-route), start the supervisor. The leader plans goals and delegates unassigned tasks. In the default supervised mode, inspect `noxlet goals` before `noxlet goals approve g1`, then inspect results before `noxlet goals accept g1`. Use the actual ID. See [YAML teams](docs/cli.md#yaml-teams).

## Supervise a trusted project

`just test` exercises the full two-task walkthrough, including competing offline answers and restart, without invoking OpenCode. For an explicitly authorized real run, first configure the [isolated worker home and model](docs/cli.md#worker-route). From the project root:

```sh
noxlet start
noxlet status
noxlet decisions
noxlet stop
# If d1 is pending, inspect and answer it while stopped:
noxlet decisions show d1
noxlet decisions answer d1 "Check the local migration only"
noxlet start
noxlet backlog
noxlet stop
```

Use `noxlet events --follow --after 0 --json` in a second terminal to follow the history. A question frees the worker slot for independent work. Its answer requeues only the affected task. Completed work is not replayed. An ambiguous run blocks further dispatch for the project and is reported as `needs_reconciliation`.

Use `noxlet report --json` for results, handoffs and observed usage. See [recovery](docs/cli.md#retry-and-reconciliation) before retrying interrupted work.

| Question | Read |
| --- | --- |
| What does Noxlet do? | [Product and terms](PRODUCT.md) · [Delivery sequence](ROADMAP.md) |
| What must a client observe? | [CLI contract](docs/cli.md) · [Active changes](openspec/changes/) |
| How is it built? | [Architecture](ARCHITECTURE.md) · [Test policy](TESTS.md) · [Review](REVIEW.md) |
| Where should a coding agent start? | [Agent instructions](AGENTS.md) |
