## Context

An external operator is already an ordinary CLI caller. Workers use a separate restricted protocol. Help explains syntax but a new operator also needs startup prerequisites, delegation boundaries and a way to resume without duplicating effects.

## Goals / Non-Goals

**Goals:** Make the binary sufficient for learning the workflow, starting in a new directory and optionally installing a short host skill. Verify with a new agent in a disposable project.

**Non-goals:** A new privilege tier, automatic host-file edits, global installation, provider provisioning, network documentation, an interactive wizard or a new resident operator.

## Decisions

- Compile Markdown from `docs/operator-guide.md` into the binary. Dispatch `guide` after member authorization and before project discovery, as raw Markdown or a JSON envelope. The binary alone is sufficient.
- Distribute `skills/noxlet/SKILL.md` as a small entry point. Delegate discovery, copying, host selection and lockfiles to `npx skills` instead of maintaining a second installer. Keep the marked operator skill out of worker catalogs. No Node.js requirement for Noxlet itself.
- Test an unfamiliar operator with the baseline and candidate binaries, separate homes and an offline adapter. Use a disposable project inside the checkout; do not touch a neighboring user project. Verify the queue, result, execution count and stopped state independently.

## Risks / Trade-offs

Host discovery varies. Provide a prompt and an optional `AGENTS.md` example; do not assume reload. A skill is guidance, not enforcement. Never treat a worker, user-supplied result or recorded choice as granting operator authority. Older binaries interpret unknown bare words as messages: recommend checking `--help` first.
