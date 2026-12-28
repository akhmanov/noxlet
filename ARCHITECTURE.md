# Architecture and invariants

One Cargo package provides a CLI and a per-project supervisor. A human, script or external agent submits commands through the CLI. The internal leader is a worker with a constrained proposal protocol.

## Project and persistence

- `project.rs` discovers the nearest `noxlet.yaml` and derives the state directory from the canonical root. `team.rs` resolves the leader, roles, agents and workflows. `operator.rs` stores local route preferences and scoped guidance.
- `store.rs` initializes only an empty SQLite database from `schema.sql`. Readers and writers require the current version. Initialization and stopped recovery take the supervisor lock. An incompatible database stays in place.
- Commit transitions and their events together. Never hold a transaction over a worker call or a stream write. `events.rs` orders notifications by project-local sequence. Clients resume after the last processed sequence and deduplicate by project and sequence.

## From instruction to result

1. A direct assignment pins resolved steps. For unassigned tasks, `lead.rs` offers a bounded window. The leader can delegate to an offered member, ask a question or wait. Revalidate the snapshot before dispatch. An unchanged idle window needs no new call.
2. `goals.rs` stores priority, roster, cycle, plan, approvals and assessment on the goal. The leader proposes up to eight tasks. Validate all assignments and earlier prerequisites before inserting any task. A stale round cannot plan or assess a reopened cycle. A continuous goal can schedule its next cycle when it goes idle.
3. `supervisor.rs` owns admission under an exclusive OS lock. `run` and `start` share recovery and scheduling. `jobs.rs` claims an eligible step and generation under the same write serialization as pause and stop. A running member cannot be assigned twice. The project limit includes the leader. A provider cooldown survives restart.
4. Record launch intent before spawning a process. `execution.rs` checks the pinned tool request against the loaded team and operator profile. The leader and tool-denied members run in a separate directory with a tool-deny policy. A trusted project worker runs as the same user at the root; this is not OS isolation.
5. `worker.rs` probes the OpenCode adapter, clears inherited environment variables, bounds output and drains both pipes. Require a consistent session, valid terminal payload and successful exit. Fence result writes by active generation and workflow or by leader round and snapshot. Do not retain raw provider output, credentials or private reasoning in events.
6. `workflow.rs` passes outputs in order. The last output becomes the task result. Dependents receive completed prerequisite results. Agents decide how to perform domain work and assess quality. `decisions.rs` binds questions to instructions and generations; one conditional answer wins, even offline. A changed instruction requires fresh guidance.

Store session mappings with the accepted transition. Scope reuse by identity, effective model, instructions and policy, plus task, revision and retry for per-task members. Durable results, answers and guidance are available independently of session reuse.

## Recovery

Pause stops new claims. Stop closes admission, drains briefly and interrupts owned children. A lost owner or unconfirmed exit blocks admission until the operator verifies termination and confirms the exact generation or round while stopped. A PID alone is insufficient. Reconciliation and retry are separate actions. Never replay a completed task on restart.
