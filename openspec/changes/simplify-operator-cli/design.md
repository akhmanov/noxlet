## Context

Roles and skills already resolve into immutable workflows. Operator routes are currently shell-only. A running OpenCode child receives one prompt at launch.

## Goals / Non-Goals

Make discovery, one-off assignment, routing and guidance available offline. Keep the existing worker transport and decision protocol. No hot injection, model-generated chat replies or new credentials.

## Decisions

- `roles`, `workflows` and `task` share the existing project resolver and queue. `roles add/edit` take text directly or from stdin. Validate names and file types before access, protect existing files and use atomic replacement for edits. Individual assignments pin a one-step text workflow.
- `config` reads and writes per-project preferences in SQLite, outside the checkout by default. Apply them at supervisor startup, below explicit environment settings. Do not store trust, executable paths, tokens or tool permissions. `worker list` reads task, generation, phase and the model recorded on each run.
- `message` stores revision-scoped task guidance or next-round lead guidance. Capture input at the claim transaction, with private message bodies outside the public event stream. A lead note is bound to a round, not proof of receipt. A task note follows that instruction across steps and restarts. The operator can inspect history without dispatch. No message is an answer or a reason to run the lead.

## Risks / Trade-offs

Persisting messages makes intent durable, but a note arriving after the final claim may never reach a worker. Show capture state rather than claiming delivery. Preserve old read/stop behavior on schema upgrade. Keep commands scriptable, including JSON errors and bounded input.
