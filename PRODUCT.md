# Product direction

Noxlet is a local, CLI-first orchestrator for teams of AI agents. Give a member work, follow the result and decide how much of the process to delegate. This page describes the target. See [the CLI reference](docs/cli.md) for what works today.

## Product boundary

The operator can be a person, an external agent or a script. Noxlet schedules work, delivers messages and results, preserves decisions and enforces operator limits. The team decides how to do the work. A coordinator is an ordinary member with instructions and permissions. A default recipient gains no additional authority.

Writing a brief and developing an application use the same queue. Instructions and reusable skills describe research, review, Git operations or any other domain process. A member can decide disputed points and report them for one request, then consult the operator first for another. Mandatory restrictions require enforcement at the operation boundary.

## First outcome

Queue two analysis tasks. One needs a human answer. The other finishes. Disconnect, stop the supervisor, answer locally, then restart. The operator can explain what ran, what is waiting, which answer applied and why the finished task did not run twice. The local fixture exercises this scenario.

## Vocabulary

| Term | Meaning |
| --- | --- |
| Project | One configured root with its own supervisor and runtime state. One project can span several repositories. |
| Team | The project's named participants, without a required hierarchy. |
| Member | A stable identity with instructions and permissions, independent of model and process. |
| Profile | Reusable adapter, model and optional effort settings. |
| Task | An assignment with a result, optionally linked to a parent and prerequisites. |
| Thread | A durable discussion, independent of any adapter session. |
| Message | Information addressed to participants; a question requires a correlated answer. |
| Run | One process attempt at one step. A retry creates a new generation. |
| Skill | Reusable instructions and resources for a process. |
| Decision | A project record with authorship, rationale and links to prior decisions. Recording a choice does not grant authorization. |
| Event | A durable observation about a committed transition, with a project-local sequence. |

## Operator model

- **Routing.** Explicit recipient, then `default_member`, then a sole member. Ambiguity is an error. Routing costs no model calls.
- **Communication.** Addressing or a subscription can wake a member. A thread post alone does not wake the group. Waiting releases capacity.
- **History.** SQLite retains work and decisions across restarts. A project skill can curate knowledge into existing documentation. Technical sessions supplement the history.
- **Authority.** Project tools require an operator grant and an eligible member. The runtime validates process completion, not deliverable quality. A provider throttle suspends admission without switching accounts or models.
