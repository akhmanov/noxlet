## Context

Direct assignment establishes identity and execution. Today a leader plans goals, workflow steps pass results forward and an operator note does not wake a worker. The target lets the same team decide independently on one request and ask first on another.

## Goals / Non-Goals

**Goals:** Keep one durable project queue and headless API. Let members coordinate through tasks, messages and decisions. Reuse existing skills across tools. Test each increment on Noxlet itself.

**Non-goals:** A workflow language, mandatory manager, Git or release policy, built-in knowledge base, package registry or LLM intent classifier. Consider MCP only after the CLI has demonstrated a missing capability.

## Decisions

1. **One CLI, different authority.** Use `init`, `start` (including foreground), `stop`, `status`, `team`, `task`, `send`, `ask`, `thread`, `decision`, `log` and `config` as the target everyday surface. Keep recovery accessible. `noxlet "text"` and `noxlet @member "text"` abbreviate `send`. `ask` requires a correlated reply; `task` requires a result. Machine callers use explicit commands and `--json`. Bind internal requests to the active project, member and attempt via a supervisor-validated capability, never a caller-supplied identity. A same-user shell with project tools is trusted execution, not isolation.
2. **Durable conversations.** A task has a discussion; a thread can predate a task. Store participants, sender, addressed recipients and reply links. Deliver explicitly addressed messages and subscribed events; ordinary thread posts do not wake the whole group. Store delivery and its event together. Scope technical sessions to a member and conversation, verify route compatibility, resume from authorized history if a session is lost. No continuous inference while idle.
3. **Task tree instead of a fixed workflow.** Replace goal planning, role templates, autonomy modes, leader protocols and workflow handoffs with ordinary assignments, dependencies, child tasks and results. Preserve independent work, explicit retry, recurring wakeups and operator controls as generic mechanisms. A wait commits its dependency before yielding the process slot. Recheck cycles in the same transaction. Resume only after the old process has exited and the expected input has arrived. Bound runs, depth and concurrency across the whole request, including subscriptions. Never infer approval from instructions, silence or a crash.
4. **Decisions outlive runs.** Capture short public rationale, alternatives, author, decider and links to the originating task or thread. A replacement references the previous decision. A record is not an operator grant. SQLite owns the history. A `project-memory` skill may curate selected knowledge into the team's existing documentation using JSON export.
5. **Portable execution.** Ordinary settings resolve from built-ins, user config, project YAML, local overrides, environment, then explicit operator options. Show provenance. Keep grants and credentials outside project control. Import a documented subset of native definitions through explicit paths. Discover project `.agents/skills/` and optional `.noxlet/skills/`, plus configured sources such as `.opencode/skills/`. Operator opt-in for home directories. Prefer project over user, diagnose collisions. Use native loading once when possible, otherwise disclose metadata and load requested instructions and resources on demand. A skill cannot authorize an effect. OpenCode first; qualify a second adapter before claiming mixed execution.

## Risks / Trade-offs

- **Silent work amplification** → deduplicate wakeups by cause and recipient, persist limits, expose refusals and pending waits after restart.
- **Instructions mistaken for guarantees** → distinguish requested consultation from a runtime-enforced approval tied to the exact action and revision. Refuse unenforceable grants.
- **Self-hosting changes the running binary** → freeze the controlling binary and state separately from the candidate. Start with fixtures, then separately authorize a bounded live trial. Track calls, interventions, blocked work, repeated context and verified results.
