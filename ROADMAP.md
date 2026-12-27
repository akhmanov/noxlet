# Delivery sequence

This is a product map. OpenSpec owns executable checklists and verification. Propose the next change when its input contracts are stable.

| Milestone | Outcome | Demonstration before advancing |
| --- | --- | --- |
| 1 · Local control loop | Built-in queue, local supervision, OpenCode, human questions and durable events. [First change](openspec/changes/establish-local-control-loop/tasks.md) | Two tasks, an offline answer and a restart without duplicated work. |
| 2 · Bounded autonomy | Event-driven lead, roles, declarative workflows, decisions with discussion, permission profiles, opt-in missions, worktrees and provider backoff. | A mission proposes a useful task, independent review requests rework, a human resolves a product choice and the loop goes idle. A denied operation stays denied. |
| 3 · Field trial | OpenSpec-only backlog, multi-repo ownership, human work protection, GitLab/GitHub review handoff, CI and bounded repair. | A real change spans two repositories. Both candidates carry current evidence. The agent can open reviews but cannot merge or deploy. |
| 4 · Distribution | Project registry, shared pools, budget strategies, more adapters and release artifacts. | Two projects share a constrained account fairly, resume independently and remain usable without a global service. |

## Before public release

Choose a license and confirm package ownership. Define supported platforms, adapter version ranges, schema compatibility and upgrade policy. Verify installation in a clean environment before publishing commands. The working name is Noxlet; no registry reservation is implied.
