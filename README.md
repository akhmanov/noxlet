# Noxlet

Noxlet is a local, terminal-first orchestrator for AI workers. The goal: queue work, close the terminal, then come back to results and a short list of decisions only you can make.

**Local control loop.** The development binary queues analysis tasks, supervises one worker, persists questions and answers, and streams committed events. The [acceptance tests](tests/control_loop.rs) use a deterministic local executable. A separate live walkthrough passed with OpenCode 2.5.1 and `niner/cx/gpt-6-luna` on macOS. No package is published.

## Develop locally

Use macOS or Linux, Rust stable with rustfmt and Clippy, `just`, and the OpenSpec CLI (initialized with 1.3.1). OpenCode is optional for development. The checks do not require a provider account.

```sh
just run --help
just run --version
just check
openspec status --change establish-local-control-loop
```

`just` uses the normal Rust installation unless `.tools/cargo/bin/cargo` exists in the checkout. For setup, worktrees and the exact checks, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Try the offline queue

Build with `just run --help`. From a directory you want to initialize, run the binary at `target/debug/noxlet` in the checkout (shown as `noxlet` below):

```sh
noxlet init
noxlet backlog add "Check whether the migration plan covers interrupted writes"
noxlet backlog
noxlet status --json
noxlet worker list
```

`init` creates an empty `noxlet.toml` and a `.noxlet/` directory. Existing TOML is validated and preserved. Other commands use the nearest `noxlet.toml` above or in the current directory. Git is optional.

State lives under `~/.noxlet/projects/<project_id>/` by default. Set `NOXLET_HOME` to override `~/.noxlet`; relative values resolve from the project root. The ID is derived from the canonical root path, so moving a project selects a different database. Repeating `init` at the same path keeps its queue.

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

Use `noxlet events --follow --after 0 --json` in a second terminal to follow the history. A question frees the worker slot for independent work. Its answer requeues only the affected task. Completed work is not replayed. An ambiguous run blocks further dispatch in that workspace and is reported as `needs_reconciliation`.

## Optional AI lead

With the same trusted route configured, use `NOXLET_LEAD=1 noxlet start` instead of `noxlet start` to let a lead prioritize existing tasks. It can select an analyst or reviewer, ask a human, or wait. Inspect the last round with `noxlet status --json` and the full history with `noxlet events --follow --after 0 --json`. Lead mode uses additional model calls and is [fixture-tested](docs/cli.md#lead-mode); the live walkthrough above used FIFO.

To require independent acceptance in either mode, declare a [reviewed workflow](docs/cli.md#reviewed-workflows) and select it with `noxlet backlog add --workflow checked "Review migration safety"`. The analyst's draft becomes final evidence only after a separate reviewer session approves it. Stop any previous supervisor and run `noxlet init` to upgrade an existing project to schema 6.

## Develop in a local worktree

For a trusted Git repository with a base commit, configure a [development workflow](docs/cli.md#engineering-workflows) and the worker route. Then queue an explicit implementation task:

```sh
noxlet backlog add --workflow development "Implement Slotcheck and add tests"
NOXLET_PROFILE=engineering noxlet start
noxlet report
```

The developer works in a detached checkout. Noxlet runs the pinned checks and sends the actual diff to a separate reviewer. Only the approved tree gets a local branch, such as `noxlet/t1`. Inspect the report and branch before integrating anything. The [Notes CLI example](examples/notes-cli/README.md) was built and corrected by live OpenCode workers in a separate test repository. Run `python3 -B -m unittest -v test_notes` from `examples/notes-cli` to test the exported result offline.

## Discover work from a goal

With `checked` declared and a trusted worker route configured, authorize up to two discovery rounds in a fresh project:

```sh
noxlet goals add "Plan recovery from a partial upload" --criteria "Identify safe retry rules"
noxlet missions add g1 --workflow checked --budget 2
NOXLET_LEAD=1 NOXLET_PROFILE=no-tools noxlet start
noxlet missions
noxlet decisions
noxlet backlog
noxlet stop
```

Use the goal ID returned by `goals add`. Discovery consumes model calls, as do triage, analysis and review. For a provider-free demonstration, run `just test`; `mission_choice_review_rework_and_idle` exercises the full scenario with local fixtures. See [missions and execution profiles](docs/cli.md#goals-and-missions) for limits and recovery.

| Question | Read |
| --- | --- |
| What does Noxlet do? | [Product and terms](PRODUCT.md) · [Delivery sequence](ROADMAP.md) |
| What must a client observe? | [CLI contract](docs/cli.md) · [Active changes](openspec/changes/) |
| How is it built? | [Architecture](ARCHITECTURE.md) · [Test policy](TESTS.md) · [Review](REVIEW.md) |
| Where should a coding agent start? | [Agent instructions](AGENTS.md) |
