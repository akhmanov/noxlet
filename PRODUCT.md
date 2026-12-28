# Product direction

Noxlet is a local tool for giving work to AI agents and following the result from a terminal. Start with one task or describe a goal and let the team plan the work.

## Product boundary

The operator can be a person, an external agent or a script. Each project has one internal leader and a declarative team. A role is a reusable template; an agent has an identity, instructions and session history. The operator owns goal activation, priority and autonomy. The leader proposes tasks, delegates and assesses progress. Noxlet schedules work, carries results, records decisions and enforces limits. Agents own domain tools and judgments about quality.

Writing a brief and developing an application use the same queue. A named assignment can run without a coordination round. The leader is a logical member, not a continuously running model. Projects are managed individually; no registry or global pool is required.

## First outcome

Queue two analysis tasks. One needs a human answer. The other finishes. Disconnect, stop the supervisor, answer locally, then restart. The operator can explain what ran, what is waiting, which answer applied and why the finished task did not run twice. The local fixture exercises this scenario.

## Vocabulary

| Term | Meaning |
| --- | --- |
| Project | One configured root with its own supervisor and runtime state. One project can span several repositories. |
| Goal | Optional desired outcome and success criteria. |
| Leader | The project coordinator. It runs on demand, with no tool access. |
| Task | A standalone instruction or one part of a goal plan, with optional prerequisites. |
| Run | One process attempt at one step. A retry creates a new generation. |
| Role | Reusable defaults for instructions, skills, model, tools and session strategy. |
| Agent | A named team member or a temporary participant in one assignment. |
| Workflow | An ordered sequence of agents. Each receives the preceding outputs. |
| Decision | A question bound to a task revision and attempt. One operator answer resolves it. |
| Event | A durable observation about a committed transition, with a project-local sequence. |

## Operator model

- **Goals.** The operator sets priority and can stop or reopen work. A finite goal can be accepted. A continuous goal goes idle between cycles until a scheduled or explicit wakeup.
- **Autonomy.** Supervised work requires plan and result approval. In manual mode the operator also releases each subsequent task. Autonomous work can finish without approval. Questions always wait for an answer.
- **History.** Decisions, results and events survive restart. Runtime sessions supplement that record. Guidance and discussion do not authorize actions.
- **Authority.** Project tools require an operator grant and an eligible role. The runtime validates process completion, not the quality of the deliverable. A provider throttle suspends admission without switching accounts or models.
