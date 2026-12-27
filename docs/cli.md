# CLI design target

See `noxlet --help` for implemented commands. This document fixes the intended public vocabulary; only flags listed in an accepted change are implementation scope.

## First local loop

| Invocation | Observable result |
| --- | --- |
| `noxlet init` | Create or recognize the local root; never overwrite existing configuration. |
| `noxlet backlog add <title>` / `noxlet backlog` | Queue and inspect local work, including blocked tasks. |
| `noxlet run` / `noxlet start` | Supervise in foreground / return after background readiness. |
| `noxlet pause` / `noxlet resume` / `noxlet stop` | Suspend admission / reopen admission / drain and stop. |
| `noxlet status` / `noxlet worker list` | Show actual supervisor state, task counts, pending decisions and current workers. |
| `noxlet decisions` / `noxlet decisions show <id>` | List pending questions / inspect context, scope, options and resolution. |
| `noxlet decisions answer <id> <answer>` | Commit one human answer, even while stopped. |
| `noxlet decisions subscribe [--after <seq>]` | Follow decision events until interrupted. |
| `noxlet events --follow [--after <seq>]` | Follow all committed project events. |

### Machine output

Operational commands accept `--json`. A successful finite command writes one JSON value to stdout. Stream commands write one complete JSON object per line, flushed promptly. No prompts, ANSI escapes, log lines or decorative banners on machine stdout. Error diagnostics go to stderr; JSON mode emits a structured error there. Exit 0 on success, 1 for an operation failure, 2 for invalid usage. Help and version are informational flags.

Example stream, one project:

```jsonl
{"project_id":"p1","sequence":8,"type":"decision.requested","data":{"decision_id":"d1","task_id":"t1"}}
{"project_id":"p1","sequence":12,"type":"decision.resolved","data":{"decision_id":"d1","task_id":"t1"}}
```

Sequence gaps are normal for a filtered stream. Without `--after`, follow from the committed high-water mark at subscription start. `--after 0` replays available history then follows. After processing event 8, reconnect with `--after 8`. A stale, invalid or unavailable cursor must not silently skip missing history. Use `decisions` for a current snapshot. Never infer approval from a disconnect.

### Later surfaces

- `decisions approve|reject|discuss|defer`, `chat`, `worker attach|message|stop|logs`: use adapter capabilities, explicitly acknowledge deferred delivery.
- `goals`, `missions`, `history`, `report`, `usage`, `resources`: inspect why work was selected, effects and consumption; unknown values remain unknown.
- `projects`, `-p <project>`, `status --all`, `decisions subscribe --all`: qualify project-local IDs and cursors. No implicit cross-project writes.
