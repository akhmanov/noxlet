# Single-project team verification

Working tree on `change/configure-single-project`, base `3e8548c` with preceding uncommitted changes. macOS, isolated temporary projects and local workers. `just check` passed rustfmt, Clippy, 112 control-loop tests, 10 project tests and 10 strict OpenSpec validations. `git diff --check` passed. A separate offline smoke test exercised plain `init`, `agents`, `workflows`, `goals add`, `task --agent` and `backlog` with the generated YAML.

## Runtime and CLI review

- The first scenarios reproduced missing commands and an ambiguous-root issue. YAML is now the default for a new project. Explicit legacy initialization, existing TOML and presets retain compatibility. Schema 12 fences older writers. One new direct runtime dependency, serde-saphyr, decodes YAML.
- Traced an assignment through the pinned role instructions, actual route and worker output. Two agents sharing a role used distinct models and sessions. A question resumed the same per-task session across restart; another task did not. Persistent reuse across tasks passed; a mismatched session was refused. Session mapping and terminal result share a transaction.
- A two-task plan initially deadlocked because every assignment looked started. Explicit assignment now bypasses triage without marking the task started before claim. Manual approval, supervised offline plan and result decisions, autonomous acceptance, priority editing, temporary workers, blocked work, reopening and scheduled wakeup were exercised. Tests advanced the saved due time locally rather than waiting on a real timer.
- A revoked tool request initially survived in the pinned assignment. A project-tool worker now requires the role grant in the supervisor's loaded configuration and an explicit trusted profile. Restart to reload edits. No real OpenCode session was launched. The installed CLI help advertised `--session`; the adapter protocol was exercised with fixtures.

## Limits

The operator controls a single local project per command. Goal graphs still use the existing internal initiative storage; older TOML projects retain legacy commands. YAML workflows are ordered handoffs. Manual approval is per task, not per model call. Continuous work without an interval awaits explicit reopening. The leader uses recorded goals, outputs and decisions plus adapter session reuse, not a separate editable memory store. No live model, provider billing, Linux or live finance acceptance was tested.
