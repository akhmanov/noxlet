# Product direction

Noxlet lets one operator supervise projects from a terminal. The operator owns goals, product choices and what ships. An AI lead finds useful work, ranks it and delegates. The runtime owns execution and enforces limits. Software delivery is the first use case; a research task must also work outside Git.

## First outcome

Queue two analysis tasks. One needs a human answer. The other finishes. Disconnect, stop the supervisor, answer locally, then restart. The operator can explain what ran, what is waiting, which answer applied and why the finished task did not run twice. This is the first milestone, not a claim about the current binary.

## Vocabulary

| Term | Meaning |
| --- | --- |
| Project | One configured root with its own supervisor and runtime state. One project can span several repositories. |
| Goal | Optional desired outcome and success criteria. |
| Initiative | Optional deliverable grouping related tasks, e.g. one OpenSpec change. |
| Task | Schedulable work with an owner source, acceptance criteria and dependencies. It can stand alone. |
| Run | One attempt at one workflow step. A retry is a new run, even if it resumes the same session. |
| Role / worker | A durable instruction and capability profile / its temporary executor. A role is not a permanent chat. |
| Workflow | A declared sequence of steps, checks, human gates and bounded rework. The lead selects one; the runtime enforces it. |
| Decision | A question with context, requester, options, recommendation and affected work. It can also be advisory. |
| Mission | A recurring, bounded search for work serving a goal. A mission can return no candidates. |
| Event | A durable observation about a committed transition, with a project-local sequence. |

## Operator model

- **Local by default.** One project works without Git, a global daemon or an external tracker. Discover the nearest project when invoked in a subdirectory. Later support explicit selection and aggregate views via a local registry.
- **One backlog view.** The built-in source owns local work. External sources retain authority over their records. For an OpenSpec-only project, disable local creation: an initiative maps to a change, tasks to owned outcomes, accepted decisions to requirements, results to evidence. Never silently fork an external task into a competing backlog.
- **Hybrid intake.** Prioritize ready work by impact, confidence and effort. Deduplicate mission findings against existing work and active human edits. Wait for a meaningful event if nothing useful is ready. Do not spend a quota just because it is available.
- **Human decisions.** Support approval, choice, free text and artifact review. Allow discussion, deferral and explicit delegation within policy. Discussion is not consent. A durable answer must reach the authoritative requirement before dependent implementation when write-back is required.
- **Reviewable delivery.** The intended engineering profile can create changes, commit, push to a feature branch, open a PR/MR and address CI or review feedback. Product changes and breaking contracts require a human decision. Merge, production deployment and new financial commitments are outside that delegation.
- **Resources.** Begin with concurrency, time and retry limits. Later add schedules, optional weighted shared pools and reserve policies. A provider with no remaining-quota signal reports unknown. Never infer a daily reset, silently switch accounts or fall back from a subscription to a paid API.

## First field trial

Use a pinned, read-only snapshot of a multi-repository OpenSpec change. For example, an environment switch during upload admits an independent invariant (never redirect a write) and an unresolved UX choice (cancel, finish in the original environment or block navigation). Keep the invariant review moving while waiting for the choice. Bind the answer to the snapshot. No project-specific assumptions belong in the engine.
