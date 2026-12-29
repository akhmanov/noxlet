## Context

This is a proposal for a single interaction contract. The commands below are design examples, not current syntax. See the [proposal](proposal.md), [trial evidence](../establish-autonomous-company/evidence.md) and [current invariants](../../../ARCHITECTURE.md).

| Observation | Consequence for this change |
| --- | --- |
| L01: an operator supplied reports and corrected confusion about 13 per-root runs vs 20 trial launches. A later choice left an earlier record current. | Make authorized state, allowance scope, unknown usage and linked supersession visible. |
| L02: `invalid_title` stopped delegation after two completed children. `payload_evidence` then discarded the proposed conclusion after further work. Recovery needed two new roots. | Preserve work receipts and evidence, reject correctable arguments during the invocation and avoid replay of prior effects. |
| L02: direct approval and delegated questions both ended in `Resolved d1.`. An approval lacked the recipient; a child result could be mistaken for the original outcome. | Show the member and actionable task path even after restart. |
| L03: the baseline failed three handoffs and three syntheses; a byte-count hint delivered one handoff. Revised wording and concise results worked on three cases each. Even operator intake rejected an 8,527-byte brief. | Move protocol details out of role instructions. Support multiline input and avoid putting a report into the next title. Rejected values were unavailable; length alone is not a proven cause. |
| A prior developer timed out after writing; L02 left an interactive probe running. | Distinguish process exit, recorded effects and actual acceptance. Check owned process cleanup, not just supervisor state. |

## Goals / Non-Goals

**Goal:** A member can understand the assignment, do work, communicate, wait and submit a useful answer without authoring a protocol envelope. An operator can reconstruct the outcome from durable state. The same operations work for an editor and an engineer.

**Non-goals:** A workflow engine, company-specific commands, automatic approval by reviewers, an autonomous release, cross-project budget enforcement or a general sandbox. Trigger scheduling, staffing and shared workspaces have independent acceptance criteria. A leftover interactive client is an operator cleanup finding, not evidence that the supervisor owns every descendant of a project tool.

## Decisions

### CLI first, one operation implementation

Extend the existing `NOXLET_CALLER` route in `src/cli.rs` and `src/collaboration.rs`. Keep the channel private to an attempt. Human and member commands share verbs and domain validation but not authority. Use the pinned executable (`$NOXLET_BIN`); never depend on an unrelated installation on PATH. Discover supported read/write operations, contacts, limits and current IDs through `whoami` and `team`. Preserve the existing project tool path for trusted workers.

| Need | Proposed member action | Effect |
| --- | --- | --- |
| Inspect | `task list`, `task show`, `thread show`, `decision list/show`, `report` | Bounded authorized projection. Default to own work and relevant handoffs. Broader project visibility requires an explicit grant. |
| Delegate | `task --to researcher --key research-1 --body-stdin "Check sources"` | Durable child ID now. Continue working or yield later. Operator intake supports the same title/body distinction. |
| Exchange information | `send` or `ask --to cto --no-wait` | Persist notification or correlated question, return receipt. No busy waiting in a worker. |
| Request a human choice | `decision request` | Link question, options and recommendation to the active assignment. Only the operator can answer. |
| Record a choice | `decision add --reason ... --alternative ... --supersedes ...` | Preserve author and history; no approval effect. |
| Wait | `yield --after <receipt>` | Stage a wait on an owned child, question or operator choice. End this invocation. |
| Finish | Plain final response, or `complete --stdin` for explicit submission; `fail` for explicit failure | Stage at most one terminal intent and finalize after validated adapter exit. |

Replace the old member `Payload` vocabulary, not JSON at other boundaries. The supervisor still validates adapter framing, session identity and exit. A document containing `{"status":"delegate"}` is ordinary result text. No sniffing, heuristic repair or compatibility mode. Conversations return plain replies and retain their existing restrictions on further work. Treat work quality as a separate review decision; `--after` means successful execution, not approval.

### One CLI, two execution profiles

`src/supervisor.rs` currently creates no channel for restricted workers. `src/worker.rs` denies all native tools there and starts Claude Code with `--tools ""`. A prompt cannot make a CLI executable under that policy.

Use the existing CLI channel as the sole member transport. No MCP, adapter-specific tools or third profile in this change. `whoami` identifies the operator or the active member. Top-level and nested help show common command syntax but hide or label unavailable operations and options. A short built-in member guide explains handoffs, receipts, waits and corrections; use the live CLI for exact options. Discoverability never replaces enforcement.

| Adapter | `tools: none` | `tools: project` |
| --- | --- | --- |
| OpenCode | Text tasks and replies, no command channel | CLI coordination and normal project tools after an explicit operator grant |
| Claude Code print mode | Text tasks and replies, no command channel | Unsupported; reject before spawn |

Move `ceo`, `cpo`, `cto` and `coo` to explicit `tools: project` in the repository roster at migration. Keep their distinct contact lists. Never infer tool access from a role, default recipient or delegation permission. Text-only members may receive tasks and questions but cannot initiate calls; reject incompatible outbound permissions with a migration hint. An operator must grant project tools separately. This is ordinary trusted same-user shell and file access, not a Noxlet-only sandbox.

The supervisor derives sender, project and active generation, checks pinned and loaded permissions and refuses operator operations. Do not expose credentials, private prompts, unrelated threads or absolute home paths. An expired caller must never fall back to operator routing.

### Inputs, correction and durable receipts

Keep a short display title and a separate bounded UTF-8 body. Route multiline material through stdin, not arbitrarily long argv or single-line labels. Pin both to the assignment revision, approval and retry identity. Pass full authorized material to the intended recipient without silently truncating it. Show compact previews with an explicit full read; maintain bounded adapter prompts, channel framing and reports. Choose and publish consistent byte ceilings after testing transport limits; accept at least the L03 8,527-byte brief and a 10 KiB result. Do not put full bodies or rejected content in diagnostic events.

Return stable field, reason, actual bytes when measured, limit and remedy. Distinguish empty input, encoding, disallowed controls and size. An invalid command makes no partial write and the same process can correct it. An explicit accepted result takes precedence over ordinary closing text. After a successful terminal intent reject conflicting effects. Normal final text remains sufficient when no explicit intent exists. Missing, invalid or excessive final output is a visible failed attempt; retain all previously committed children, replies and decisions. Permit an explicit bounded synthesis-only follow-up referencing those receipts, without re-running earlier work or retaining raw rejected provider output.

### One-slot execution and recovery

Immediate actions commit the effect and receipt together. Deduplicate a stable operation key by project, source assignment/revision and operation across resumptions, not just the current generation. Same key and input returns the first receipt; changed input conflicts. Persist receipts before acknowledging and expose them on resume, including when a parent fails before yielding. Intentional identical assignments can use different keys.

For `yield`, `complete` and `fail`, acknowledge **staging**, not completion. Bind the intent to the current attempt, reject another terminal choice and fence all late calls. On validated clean exit, atomically finalize job, event and wait edge or result. Recheck the target in that transaction: an already finished child or resolved question cannot miss its wakeup. Release the slot; only matching results resume the parent, once, including a failed child disposition. Enforce run reservations, authority, dependency ownership and cycle checks. Never park a running process in `wait` on a one-slot team.

A crash, timeout or lost acknowledgement cannot imply success. Preserve accepted effects, distinguish provisional intent from commit, quarantine uncertain process exits and use stopped reconciliation before explicit retry. No automatic replay. Verify exact-generation cleanup of controller-owned processes and inspect separately launched trial clients explicitly.

### Operator follow-through

Use the decision's recorded task and member, not the current default. After answering, offer `task show` for the associated task and its immediate parent when present. Never imply the task is done. Keep the current operator decision JSON stable. The operator can still inspect an offline answer after restart.

## Risks / Trade-offs

- **Unrestricted commands for former tool-free leads** → require explicit project tool trust. Test unsupported adapters and denial before launching a model.
- **Long input or recursive context growth** → bound transport and projections, reference existing results by ID, never pass arbitrary-length payloads in argv.
- **A response lost after an effect** → exercise receipt replay, early child completion, parent interruption and stale attempts on real SQLite state.
- **Plain text could describe a failure** → show execution status separately from independent content acceptance. Do not infer either from prose.

## Migration Plan

Stop the old controller and retain its binary and state. Rehearse on isolated state. Update both adapters, project roles, current documentation, examples, deterministic workers and company rehearsal together. If storage changes, follow the repository's incompatible-schema policy and document recovery with matching state. Keep historical trial evidence intact. Run offline checks before any separately authorized subscription comparison.
