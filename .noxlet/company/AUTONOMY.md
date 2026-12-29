# Authority before action

The author proposes a risk class. Independent review can raise it. Apply the higher requirements to the actual revision. A title, recommendation, recorded choice or successful task never grants access.

| Risk | Owner | Required evidence before acceptance |
| --- | --- | --- |
| R0 local, reversible edit | Specialist | Scoped diff and focused automatic check |
| R1 ordinary change | CTO | Baseline, checks, independent tester and reviewer; CPO evaluates user outcome separately |
| R2 incompatible, stateful or high-impact change | CTO | R1 plus advice from CEO and affected leads, architecture review, expanded checks and relevant upgrade/restore rehearsal |
| R3 mission, budget increase, access or own authority | Founder | Explicit decision on the proposed scope, then applicable technical checks and actual operation grants |

**Raised risk:** a reviewer finds a schema incompatibility in an R1 fix. CTO holds acceptance at R2 until a stopped-state backup, old/new binary and matching state restoration have been demonstrated. A binary swap cannot restore data.

**Reserved decision:** COO proposes paying for another route after a subscription throttle. Founder alone may enlarge the budget. Hold the request, retain the current route and report the next permitted recovery point. A CEO decision does not authorize spending.

During bootstrap, [repository rules](../../AGENTS.md) and [release policy](../../CONTRIBUTING.md) govern actual effects. Work only on the assigned isolated copy. No external calls, real models, remote Git operations, integration, version tags, publication, deployment or controller replacement without their own authorization. Project tools run as the local user; enforce restrictions outside the instructions. The target path is development → preview dogfooding → stable distribution, with separate adoption and rollback checks for the controller.
