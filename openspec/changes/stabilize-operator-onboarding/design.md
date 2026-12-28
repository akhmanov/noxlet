## Context

The compiled help leaves names such as `unschedule`, `--with` and `--effective` unexplained. `team` lists routes but does not identify which member receives an unaddressed task. `config` and `config show` expose saved preferences; `config show --effective --json` and `team --json` expose the same resolved snapshot.

## Goals / Non-Goals

**Goals:** Make the common path self-explanatory, compare overlapping surfaces, exercise custom setup and verify an installed binary in Linux. Separate user prerequisites from contributor tooling.

**Non-goals:** Breaking existing scripts on the basis of an audit, adding aliases, publishing packages or archiving unaccepted changes.

## Decisions

1. Use the existing routing rule for the human roster. Cover default, sole member, missing default and empty team. Keep stdout JSON and saved state intact. Document one preferred command per operator question.
2. Verify a new project from an operator-authored team file, using the existing fixture as an OpenCode stand-in. Check offline refusal, work intake, a pending decision, answer while stopped, restart and report.
3. Use a disposable Linux container with only build inputs, tests and examples. Install into a temporary prefix. Keep host credentials, state, local model settings and the pending trial outside the container.

## Risks / Trade-offs

An available container engine is not proof of platform support. Record the actual architecture, distribution, commands and gaps. Fix only reproduced obstacles. Separate historical OpenSpec evidence from the current navigation without promoting obsolete contracts.
