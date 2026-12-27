# Architecture and invariants

Target design. Start with one Cargo package and one binary. Introduce modules when a behavior needs them; the table below describes ownership, not a directory scaffold.

```text
operator / AI lead → CLI → validated commands → domain transitions → SQLite + events
                         ↑                             ↓
                     read views             supervisor → adapter → worker process
                                                      ← observations
```

## Boundaries

| Owner | Responsible for |
| --- | --- |
| CLI | clap argument parsing, context selection, JSON/NDJSON and human rendering. No transition rules in printers. |
| Domain | Eligibility, dependencies, state machines, decision scope, permissions and retry limits. Pure Rust values, explicit time input. |
| Store | Project migrations, conditional writes, event append, read views and durable work claims. Use rusqlite; keep blocking SQLite calls off Tokio executor threads. |
| Supervisor | Single project owner, bounded admission, child lifecycle, draining, reconciliation and wakeups. `run` and `start` share this path. |
| Adapters | Convert local source, OpenCode, Git and later remote systems into typed requests and observations. Isolate provider-specific syntax and capabilities. |
| AI lead | A role using the same operations as the CLI with fewer privileges. Proposes scope, assignments and outcomes; cannot authorize its own escalation. |

Use TOML for project configuration, Markdown for instructions and goals, serde at serialization boundaries and tracing for diagnostics. Add dependencies only with their first consumer. Start with plain terminal output. A richer terminal, other platforms and a plugin ABI are not prerequisites.

## Ownership and persistence

- `noxlet.toml` identifies a project root; `.noxlet/` holds versioned inputs. `NOXLET_HOME` overrides `~/.noxlet`. Store project-local DB and logs under `projects/<local-id>/` there. Resolve identity from the canonical root in local state, not from a repo-supplied path, display name or a shared clone identifier.
- A local SQLite transaction validates the expected version, writes the transition, appends the event and records any work to reconcile. Commit before notifying subscribers. Keep transactions short; never hold one over a subprocess, user prompt or network request. Use foreign keys, bounded busy handling and transactional schema changes. Refuse newer unsupported schemas.
- One process owns dispatch per project via an exclusive OS lock. CLI clients can read committed views and submit durable commands while it is down. A Unix socket may accelerate notifications or attach later. Losing the socket must not lose state. No global process is required.
- Event order is per project. A client resumes after its last **processed** sequence. Reconnects can redeliver; deduplicate by `(project_id, sequence)`. Never conflate a wall clock with ordering. A multi-project subscription needs a cursor per project.

## From task to result

1. Reconcile existing claims before admitting work. Claim an eligible task, workflow step, attempt generation and workspace atomically. Pause only prevents new admission. Bound parallelism across all roles, including the lead.
2. Record launch intent before spawning a child with explicit argv, working directory and a minimal environment. Record child identity and adapter session separately. Keep fresh context per task; resume only a verified session for that task. Version-probe OpenCode rather than assuming old flags such as `run --dir` still work.
3. Treat streamed output as untrusted observations. Drain both pipes, cap retained output, validate the terminal result, exit status, required evidence and current ownership. Commit a terminal outcome once. A decision request releases worker capacity and leaves a durable dependency.
4. An expired lease does not prove process death. Fence stale reports by generation; reconcile child identity, workspace and external receipts. An ambiguous spawn or unconfirmed external action requires reconciliation, never blind replay. A PID alone cannot authorize a signal. Only reuse a workspace when the previous writer is known to have stopped.
5. On explicit stop, close admission, drain for a bounded interval, then interrupt confirmed owned children. Persist interruptions and unresolved cases. Background startup acknowledges readiness only after ownership and recovery succeed.

## Decisions and authority

Capture origin, affected tasks, expected revision, options and effect scope. One answer wins a conditional update. A resolved question stays in history even if its source task closes. A changed artifact, target or grant invalidates execution authority; ask again for the new scope. Preserve the old answer. Write-back to a source and remote delivery are separate, idempotent operations with recorded receipts; unresolved writes keep dependent work blocked.

The effective policy intersects operator limits, project, role, workflow and target. Explicit deny wins. Temporary grants are scoped to one action, task, initiative or project. An untrusted checkout must not give itself new capabilities. Enforce technical limits at execution, including the child environment and tools. Prompts are not isolation. A same-user subprocess with unrestricted shell access is trusted, not sandboxed. Fail closed if a required boundary cannot be enforced. Restrict the first trial to explicitly trusted local work. Never persist credentials, raw provider environments or private reasoning in logs or events.

## Scaling the loop

Wake the AI lead on coalesced work, completion, failure, decision, schedule and restored-capacity events. Persist progress so the lead does not wake on its own bookkeeping. Missions are opt-in and budgeted. After explicit throttling, stop issuing work to that pool; resume only on reliable reset evidence or a bounded probe. No fallback to a paid route.

Workspace strategies can later include existing directories, worktrees, clones and custom setup. Default engineering isolation is one worktree per initiative per repository, with a write claim per canonical checkout. Exclude active human changes. Track each repository's base, head, checks and review URL separately. Shared pools use a separate local SQLite ledger with weighted, expiring leases. Reconcile across stores; do not assume one atomic transaction across projects and a pool.
