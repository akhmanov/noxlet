# Delivery sequence

OpenSpec owns implementation checklists and verification. Earlier experiments remain historical evidence; the [current CLI](docs/cli.md) describes the supported contract.

| Milestone | Demonstration |
| --- | --- |
| Local control loop | Two tasks, an offline answer and a restart without duplicated work. |
| Single-project coordination | A YAML team with an event-driven leader, named assignments, ordered handoffs, dependencies, scoped sessions and operator approvals. |
| Recovery and resource limits | A lost attempt blocks admission until confirmed; a provider cooldown survives restart. |
| Field trial | With separate authorization, exercise the current YAML contract with real workers, including session reuse, interruption and operator inspection of results. |

## Before public release

Choose a license, verify package ownership and document supported platforms and adapter versions. Verify installation in a clean environment before publishing commands.
