# Bootstrap verification · 2026-12-27

Scope: task 1.1, initial repository tree, macOS arm64, Rust stable 1.101.0, OpenSpec 1.3.1.

- `just check`: rustfmt, Clippy with warnings denied and strict OpenSpec validation passed. Cargo compiled the test target; there were zero Rust tests at bootstrap.
- `just run --help` built the binary. In an empty temporary working directory with isolated HOME and NOXLET_HOME, both `--help` and `--version` exited 0 with empty stderr, reported the CLI name / `0.1.0-dev` and left no state.
- OpenSpec generated the propose, explore, continue, apply and archive workflows. `openspec instructions apply --change establish-local-control-loop --json` detected all four artifact types and ten tasks. The review skill was exercised on hypothetical competing answers, disconnected consumers and ambiguous worker exit; it identified the conflict, consumer cursor and stale ownership boundaries.

This verifies the development entrypoint only. No supervisor, persistence, agent adapter or delivery qualification yet. Add evidence for each implemented outcome on its own candidate.
