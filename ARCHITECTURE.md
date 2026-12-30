# Architecture and invariants

One Cargo package provides a CLI and a per-project supervisor. A human, script or external agent submits commands through the CLI. Direct tasks require no coordinator.

## Boundaries

The [collaboration design](openspec/changes/enable-member-collaboration/design.md) moves planning, moderation and quality decisions into member instructions and skills. The runtime owns caller authority, limits, durable tasks, threads, messages, waits and revisable decisions. Adapters launch tools and manage native sessions. A member can use multiple independent contexts. A session is never the sole record of an agreement. A future transport must use the same operations and authority checks as the CLI.

## Project and persistence

- `project.rs` discovers the nearest `noxlet.yaml` and derives the state directory from the canonical root. `team.rs` resolves profiles, Markdown and inline members. `operator.rs` stores local route preferences.
- `team.rs` combines user, project and local execution settings. `skills.rs` reads catalog metadata, validates names and activates an explicitly requested skill at intake. Project tools remain subject to the separate operator grant. State-only commands such as `status` and `stop` resolve project identity without parsing mutable team or skill files.
- `store.rs` reads absent state through a query-only in-memory schema. First writes stage the schema and transaction in a private file and publish without replacing an existing queue. A losing writer applies its database-only operation to the winner. `start` prepares state before taking ownership; explicit `init` and stopped recovery take the supervisor lock first. An incompatible database stays in place.
- `ui.rs` renders operator output. `cli.rs` preserves machine responses and the member protocol; event streams keep their own cursor and flush rules.
- `onboarding.rs` resolves operator trust outside the project, separately from project tool access. It checks adapter paths without launching them. An authorized background start passes its root and profile to the foreground child. Login is an explicit interactive operation with the isolated worker home.
- `connection.rs` owns the user fallback and optional provider-scoped OpenCode snapshot. Only explicit setup accesses a personal login. Authorized startup provisions a separate per-project copy for matching routes; the connection generation separates native sessions. The default file references a private OpenCode home, never an exported secret. Project and member settings retain precedence.
- Commit transitions and their events together. Never hold a transaction over a worker call or a stream write. `events.rs` orders notifications by project-local sequence. Clients resume after the last processed sequence and deduplicate by project and sequence.

## From instruction to result

1. `store.rs` resolves explicit, default or sole membership before intake. An ambiguous request writes nothing. Pin instructions and requested execution settings in the same transaction as the queue event. `jobs.rs` applies operator overrides at claim time; the attempt route drives launch, session reuse, cooldown and reporting. Variants share a model cooldown.
2. `assignment.rs` stores one resolved member per job. A job executes either a task or one delivery. They share the scheduler, not public identities. Task prerequisites reference earlier successful tasks. A due schedule advances atomically with creation of its next assignment.
3. `supervisor.rs` owns admission under an exclusive OS lock. Foreground and background modes share recovery and scheduling. `jobs.rs` claims work under the same write serialization as pause and stop. A running member cannot be assigned twice. A provider cooldown survives restart.
4. Record launch intent before spawning a process. `execution.rs` checks the pinned tool request against the loaded member and operator profile. Trusted project work uses the pinned workspace or company root. Tool-denied members run in a separate directory. Both adapters run in dedicated process groups; monitoring begins before launch acknowledgement and joins group cleanup before finalization. A lost owner is reconciled, never signalled by historical PID.
5. `worker.rs` probes the configured OpenCode and Claude Code adapters, clears inherited variables, bounds output and drains both pipes. Require consistent session identity, a valid terminal adapter frame and successful exit. Fence result writes by generation and assignment. Never retain raw provider output, credentials or private reasoning in events.
6. `decisions.rs` binds questions to instructions and generations; one conditional operator answer wins, even offline. An approval gate survives instruction changes and requires a fresh answer. A decision record has its own identity and supersession chain. It cannot satisfy a gate.

## Conversation delivery

Operator `task show` reads direct prerequisite IDs from immutable dependency edges separately from unresolved blockers. Human `status --verbose` reads queued delivery pointers and current failed delivery sources from the same transaction as the counts. A historical failed attempt can belong to a recovered or requeued job. Source IDs identify the original post, never an inferred match by title, recipient or attempt order.

Thread subscriptions wake members only on operator message events. Replies never wake subscribers, and a direct answer resumes only the waiting caller. This prevents a single reply from triggering duplicate work or a cascade of new calls. Commit the message and unique recipient deliveries together. A project-local client key identifies a repeat request; changed content with that key is a conflict.

`ask`, `wait` and `chat` read committed operator question deliveries and their replies by message and job ID. A client timeout or exit does not change delivery state. No read transaction spans the wait.

Store session mappings with the accepted transition. Scope reuse by identity, effective model, instructions and policy, plus task, revision and retry for per-task members. Durable results, answers and guidance are available independently of session reuse.

When a history item duplicates the active delivery or the correlated answer, retain its identity and position and reference `instruction` or `consultation.result` in the same prompt. Never discard an unrelated post because the text matches. This optimization does not depend on session reuse or alter persisted history.

## Attempt accounting

`worker.started` commits the prompt byte count and whether a session was requested with launch acknowledgement. `worker.measured` commits optional step, tool and cache counts with the observation. Measurements do not certify a result: a crash before the fenced result commit still requires reconciliation. Validate the stream and session before attributing counters. Model text is data, never an action. Invalid final text fails with a fixed code; command validation explains correctable refusals to the live caller.

`report` joins events and observations by job and generation in one read transaction. Summarize the same acknowledged launches by member route and by root request. The job state is current; the run state describes that generation. Failure history survives retries. A missing observation after launch is unknown, not zero. A missing launch acknowledgement does not authorize replay.

Schema 18 stamps queue entry at creation and on transitions back to queued. Claim pins queue age and retry classification. `start --trace` adds post-compaction prompt sizes to the acknowledged run, and validated adapter detail and authenticated command counters to the observation transaction. `trace.rs` keeps fixed categories and numeric metadata; raw tool traffic and request fingerprints never enter trace storage. A crash may leave prompt detail without observations. Reads use the existing report grant, restrict roots before filters and expose no new task content. Measurement does not change result authority or justify replay.

## Member delegation

`collaboration.rs` transports member CLI calls on an attempt-local loopback channel. `member.rs` validates commands and stores keyed receipts in the same transaction as immediate effects. The supervisor supplies the sender and project. A fresh random capability lives in the worker environment and supervisor memory only. The CLI routes member calls before project discovery. The channel is closed at attempt completion and never grants operator operations. This is a protocol boundary within trusted same-user execution, not a sandbox.

Check ownership, revision, generation and pinned versus loaded recipients under the same immediate transaction as child insertion. Recheck the delegation chain at dispatch. Never delegate back to a member already in the chain. Count all generations across the root request and reserve one invocation per queued, waiting or blocked task. Creating work and waiting are independent. `yield`, `decision request`, `complete` and `fail` stage an intent on the running generation. Validated exit commits the disposition and wait edges atomically, omitting already terminal targets. Each matching completion or stopped reconciliation removes its edge and the last one requeues the parent. Failed finalization never undoes committed calls. A task revision covers both title and multiline body.

## Recovery

`recovery.rs` derives workspace holds from acknowledged project writer failures and interruptions, excluding exact operator inspections and settlements. Claim skips held destinations without charging them. Member handoffs and addressed deliveries check the same failure history. An inspection alone neither retries nor settles a cycle. `status --watch` releases each snapshot before rendering and waiting. Task-scoped operator deliveries inherit series membership by root; thread membership alone still grants no budget.

Schema 20 fences old supervisors that would ignore workspace and timeout metadata. `init --upgrade` validates a stopped version 19 queue under the project lock and an immediate transaction. It changes only the version. `assignment.rs` pins canonical workspace identity in the existing assignment. Delegation, scoped deliveries and continuation copy that identity. `execution.rs` checks the target before spawning; team discovery, the authenticated member channel and durable state stay with the control project. A working directory is not a sandbox. The worker monitor enforces the lower of the pinned and loaded timeout.

The stopped operator can settle an inspected leaf writer timeout using a revision and reason. A `cycle.resolved` event with `inspected_revision` instead of a replacement points to that decision. The failed run and launch charge remain; the controller does not independently certify the inspected content.

Pause stops new claims. Stop closes admission, drains briefly and interrupts owned children. A lost owner or unconfirmed exit blocks admission until the operator verifies termination and confirms the exact generation while stopped. A PID alone is insufficient. Reconciliation and retry are separate actions. Never replay a completed task on restart.

`recovery.rs` checks the direct parent's pinned and loaded recovery grants, delegation chain, original instruction and worker definition. A confirmed text-only transient can reserve one retry before wake-up. Other eligible checks require an explicitly linked replacement and a separate acceptance record. Recovery events and keyed receipts commit with their effects. Failed generations remain history. A review contract is a trusted role declaration; no project tool is automatically replayed. A staged uncertainty signal fences admission even when a bad exit invalidates the worker's result. `cycle.rs` distinguishes a returning manager from an unresolved operator decision; neither can silently admit a successor.

## Bounded autonomous cycles

`cycle.rs` binds ordinary root tasks to an operator-owned grant. Schema 19 derives series membership by root, never by thread. A queued job reserves a charge, a claim consumes one generation and a staged return holds its own place. The supervisor advances a successful tree and transfers the successor reservation in a single transaction. Only the active coordinator can stage the next brief. The original assignment and local limits bound later roots; current execution checks still apply. `task --every-minutes` instead repeats a fixed assignment after root success.

Progress reports commit with event cursors, without a model or free worker slot. A stopped read never advances work. The series deadline limits admission, not the lifetime of an authorized process. Pause, cancellation, reconciliation and cooldown remain separate controls. See [the cycle contract](docs/cli.md#bounded-cycles).
