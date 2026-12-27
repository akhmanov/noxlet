# Noxlet

Noxlet is a local, terminal-first orchestrator for AI workers. The goal: queue work, close the terminal, then come back to results and a short list of decisions only you can make.

**Development bootstrap.** The Rust binary currently exposes `--help` and `--version`. Scheduling, persistence and agent execution are planned. No package is published. Start with the [first change](openspec/changes/establish-local-control-loop/proposal.md).

## Develop locally

Use macOS or Linux, Rust stable with rustfmt and Clippy, `just`, and the OpenSpec CLI (initialized with 1.3.1). OpenCode is optional for development. The checks do not require a provider account.

```sh
just run --help
just run --version
just check
openspec status --change establish-local-control-loop
```

`just` uses the normal Rust installation unless `.tools/cargo/bin/cargo` exists in the checkout. For setup, worktrees and the exact checks, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Intended experience

These commands illustrate the planned local loop, not an installation recipe:

```sh
noxlet init
noxlet backlog add "Check whether the migration plan covers interrupted writes"
noxlet start
noxlet worker list
noxlet decisions subscribe --json
```

The operator can answer a question even while the supervisor is stopped. Other tasks can run while a decision is pending. No web dashboard or database service is required.

| Question | Read |
| --- | --- |
| What does Noxlet do? | [Product and terms](PRODUCT.md) · [Delivery sequence](ROADMAP.md) |
| What must a client observe? | [CLI contract](docs/cli.md) · [Active changes](openspec/changes/) |
| How is it built? | [Architecture](ARCHITECTURE.md) · [Test policy](TESTS.md) · [Review](REVIEW.md) |
| Where should a coding agent start? | [Agent instructions](AGENTS.md) |
