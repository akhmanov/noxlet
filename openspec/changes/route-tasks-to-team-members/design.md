## Context

`team.rs` synthesizes a coordinator even when the file omits one. Direct assignments already pin a step; unaddressed work goes through `lead.rs`. The new path can reuse that step and the existing queue without a second scheduler. See the [proposal](proposal.md) and [target architecture](../../../ARCHITECTURE.md).

## Goals / Non-Goals

**Goals:** Inspect a team offline, queue an unambiguous standalone assignment, and verify which member and execution settings ran. A single inline member needs only instructions.

**Non-goals:** No general import of native agent formats, global configuration merge, third-party skill loading, per-task model overrides or member-to-member commands in this slice. No automatic migration or live spending.

## Decisions

1. **One roster.** Resolve `.noxlet/team/<id>.md` and project `team` entries together. Markdown bodies supply instructions; optional frontmatter supplies description and execution settings. A YAML mapping can override individual fields. A path is an explicit definition, not an overlay on a different discovered file. Resolve bounded files within the canonical project root and reject conflicting sources. Reuse the current YAML parser. `init` and the starter example must demonstrate direct work.
2. **One recipient at intake.** Replace `--agent` with `--to`. Select explicit ID, configured default or sole member, in that order. Pin before committing the task and event together. A leader call would add cost and make identical inputs route differently. Remove standalone lead triage; retain explicit goal planning only for projects configuring a leader during the transition. No synthesized team member or mandatory leader route. Existing explicit workflow and role selectors remain mutually exclusive with `--to` until their own retirement.
3. **Identity and execution are separate.** A named project profile supplies adapter, model and optional effort. Member fields override profile fields; an omitted adapter defaults to OpenCode. An omitted model can use the operator default. Allow offline intake without credentials; report an unresolved model and block execution until configured. Resolve operator route overrides consistently in inspection and dispatch. Reject unsupported combinations rather than substituting a model. `NOXLET_PROFILE` currently gates tool access in `execution.rs`; keep this operator grant separate from model selection. A project profile cannot grant trust, choose an executable or supply credentials.
4. **Preserve execution evidence.** Persist member, instructions and requested execution settings on assignment. Record the effective route on each attempt. Recheck current identity, tool eligibility and operator authorization before launch. Reuse a session only with matching member, context, instructions, adapter, model, effort and policy. Preserve the launch-intent record, generation fence and stopped reconciliation for ambiguous exits.

## Risks / Trade-offs

- **Two sources for the same ID** → show the source and overrides in inspection; reject ambiguous inputs before writing state.
- **Adapter support varies** → verify supported effort mapping against the selected executable and route. An unverified mapping is a gap, not a successful execution. Test refusal with fixtures.
- **Temporary goal surface** → test a leaderless project and an explicitly configured goal separately. No goal-only requirements may leak into standalone scheduling or startup.
- **Old state and mixed binaries** → stop using the original binary, retain old state and use a separate home for the candidate. Refuse incompatible snapshots before writes. Roll back by returning to the original binary, project configuration and home.
