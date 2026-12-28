## Context

Audit: `lead.rs` fixes a role enum, `workflow.rs` hardcodes two sequences, `worker.rs` mixes prompts with transport, `jobs.rs` and `supervisor.rs` dispatch by job title, `findings.rs` identifies gates by profession, and `initiatives.rs` assumes every project needs Python. Git checks and publication already have an execution boundary in `engineering.rs`.

## Goals / Non-Goals

Plain tasks require no setup beyond the existing route. Project files can define a single role, a chain of output handoffs, independent gates and bounded returns. No plugin ABI, arbitrary scripts in Markdown, privilege grants from the checkout, or new provider calls.

## Decisions

- Use one ordered interpreter rather than parallel engines or aliases for built-in professions. Unique role IDs identify steps. Outputs replace the current draft. Gates attest it or return to an earlier producing step. The current draft, prior outputs, gate evidence, resolved Markdown and limits travel in the serialized workflow. Questions resume the same step. A fresh restart discards candidate outputs, not history.
- Separate files under `.noxlet` are editable inputs, not executable configuration. Plain Markdown supplies instructions and optional local skill text. Operator environment owns role routes and concurrency. The optional lead has a fixed proposal protocol and no authority to alter the offered steps. Its guidance can be customized separately.
- Explicit Git workflows require a single producer, pinned commands and a final independent gate. A Python probe is an optional adapter, not an occupation or a prerequisite for Git. Keep the existing guarded publication, checks and reconciliation. Text tasks do not enter Git delivery. Retain the old inline syntax as a compatibility preset and decode prior queued snapshots without consulting edited files.

## Risks / Trade-offs

Validate names, file boundaries, duplicate steps, return targets and adapter constraints before intake. Refuse ambiguous configuration and preset overwrites. Preserve generation fences, role-specific findings, no-tools execution and operator limits. No automatic migration of rejected live work or unapproved delivery.
