# Project-defined workflows · 2026-12-27

Working tree on `change/configure-agent-workflows` at `3e8548c` with the earlier initiative and recovery changes. macOS, isolated local fixture processes only. `just check` passed rustfmt, Clippy with warnings denied, 95 control-loop tests, nine project tests and eight strict OpenSpec validations. `target/debug/noxlet init --help` lists both presets.

## Runtime and CLI review

- Initially `init --preset` failed at argument parsing and a single translator role was refused. `tests/teams/mod.rs` now exercises both starters, project file conflicts, malformed steps, missing files, path traversal, skill inclusion, per-role model overrides and prior queue compatibility. A preset installation initially wrote files before detecting a live supervisor. Installation now runs under the same exclusive lock as initialization. A symlinked roles directory is refused.
- Traced `backlog add --workflow research` from file validation through the stored step snapshot, lead delegation, producer output and independent verification. Removing the project role files after intake did not change the running workflow. The editor sent the article back to the writer, which asked a question. An offline answer and restart produced the revised article without repeating research. The final report has role-indexed outputs and no software-specific QA field.
- A separate goal outside Git was initially refused at initiative creation. The lead now plans two dependent text tasks, the second consumes the first result and the lead assesses both. The initiative has no branch. The coordinator's custom triage instructions were observed by the fixture.
- A text role called `developer` used the tool-denied workspace. `maker` and `reader` required explicit engineering authorization for Git and delivered a checked note without Python. A separate example uses the optional finance probe. Legacy queue data is interpreted via the compatibility preset, and schema 10 prevents older supervisors from running the new format. The existing stale approval, stop, lost receipt, retry, cooldown and decision-race checks passed.

## Limits

Ordered producers precede gates; a role occurs once per definition. Git permits one producer and requires a final independent gate. The optional CLI probe still targets Python. Role and skill files are instructions, not executable plugins. Lead triage guidance is editable; its proposal protocol and permissions remain runtime-owned. Per-role model routes are operator settings. The software starter checks whitespace only until configured. No real model, Linux or live finance acceptance was exercised in this change.
