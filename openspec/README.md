# Noxlet change index

OpenSpec tracks work on Noxlet. `openspec list --json` counts checklist items; it does not decide which historical contracts still apply. Use [the current CLI](../docs/cli.md) and [architecture](../ARCHITECTURE.md) for implemented behavior. Keep the original evidence with its change, including unsuccessful trials.

## Active work

| Change | Scope |
| --- | --- |
| [contain-worker-effects](changes/contain-worker-effects/evidence.md) | Worker effects, admission, live company overview and L14 results. |
| [show-assigned-timeout](changes/show-assigned-timeout/evidence.md) | L14: pinned timeout caps in verbose task detail. |
| [clarify-workspace-holds](changes/clarify-workspace-holds/evidence.md) | L14: distinguish workspace inspection from cycle settlement. |
| [distinguish-cycle-history](changes/distinguish-cycle-history/evidence.md) | L14: recorded generations and historical guidance. |
| [continue-inspected-work](changes/continue-inspected-work/proposal.md) | L13: one company queue, explicit workspaces, member deadlines and inspected timeout settlement. |
| [close-inactive-cycle-questions](changes/close-inactive-cycle-questions/proposal.md) | Keep expired and cancelled cycle questions out of actionable decision queues. |
| [read-fragmented-member-requests](changes/read-fragmented-member-requests/proposal.md) | Honor bounded member channel reads across loopback fragments. |
| [explain-effective-tool-grants](changes/explain-effective-tool-grants/proposal.md) | Match offline tool-access diagnostics to effective startup grants. |
| [fence-settled-replacements](changes/fence-settled-replacements/proposal.md) | Keep stopped recovery from abandoning a queued linked check. |
| [show-recovery-disposition](changes/show-recovery-disposition/proposal.md) | Distinguish accepted replacements from unresolved failures in status and task lists. |
| [recover-autonomous-execution](changes/recover-autonomous-execution/proposal.md) | Scoped child recovery, bounded retry and actionable escalation. |
| [show-thread-task-scope](changes/show-thread-task-scope/evidence.md) | L11 integrated: identify a task note in a discussion. |
| [show-decision-task-source](changes/show-decision-task-source/evidence.md) | L11 integrated: task sources in verbose decision inventory. |
| [show-task-prerequisites](changes/show-task-prerequisites/evidence.md) | L05 integrated: direct prerequisites in operator task detail. Blind user comparison still open. |
| [distribute-prebuilt-releases](changes/distribute-prebuilt-releases/tasks.md) | Stable installation verification still open. |

## Completed work and field trials

The references below identify local checkpoints, not published releases. Follow the [roadmap](../ROADMAP.md) for acceptance criteria.

| Change | Scope |
| --- | --- |
| [show-failed-delivery-sources](changes/show-failed-delivery-sources/evidence.md#integration-checkpoint) | L10 integrated: thread and source message for current failed deliveries. |
| [bound-autonomous-cycles](changes/bound-autonomous-cycles/evidence.md#l11--first-continuous-company-trial) | Shared series limits, coordinator-selected work and periodic reports. Two local outcomes; assisted recovery. |
| [adopt-independent-handoffs](changes/adopt-independent-handoffs/evidence.md) | Apply L09 to ready pairs and evaluate a traced company cycle. |
| [observe-agent-execution](changes/observe-agent-execution/evidence.md) | Opt-in execution measurements for operators and authorized members. |
| [show-queued-deliveries](changes/show-queued-deliveries/evidence.md) | L06 integrated: inventory queued messages across discussions in verbose operator status. |
| [unify-member-interactions](changes/unify-member-interactions/evidence.md) | CLI-first member operations, reliable handoffs and operator follow-through. |
| [establish-autonomous-company](changes/establish-autonomous-company/proposal.md) | Repository team, federated governance and measured bootstrap from discovery to a verified improvement. |
| [resume-work-next-day](changes/resume-work-next-day/evidence.md) | Accepted: one offline answer and one new editor launch, no replay. |
| [guide-first-conversation](changes/guide-first-conversation/proposal.md) | Guided setup, waiting for answers, chat and first-use specialists. |
| [reuse-opencode-connections](changes/reuse-opencode-connections/proposal.md) | User model selection and optional scoped OpenCode login reuse. |
| [prepare-local-distribution](changes/prepare-local-distribution/evidence.md) | MIT, version policy, native archives and local installation checks. |
| [stabilize-operator-onboarding](changes/stabilize-operator-onboarding/evidence.md) | Completed at `ac806e0`: CLI audit, custom team setup and Linux installation. |
| [evaluate-editorial-team](changes/evaluate-editorial-team/evidence.md) | Completed at `307beb6`: assignments 4 and 5, a non-code handoff and paired factual review. |
| [verify-first-model-result](changes/verify-first-model-result/evidence.md) | Completed at `754bffb`: obtain and verify a single model result before stopping. |
| [verify-first-use](changes/verify-first-use/evidence.md) | Completed at `dfd10d6`: try the documented offline queue in a clean project. |
| [explain-worker-usage-and-failures](changes/explain-worker-usage-and-failures/evidence.md) | Completed at `76179e0`: step and cache reporting, payload diagnostics and direct transport feasibility. |
| [measure-adapter-overhead](changes/measure-adapter-overhead/evidence.md) | Completed at `68f32f5`: adapter controls, context selection and the cost of a known handoff. |
| [observe-team-run-costs](changes/observe-team-run-costs/evidence.md) | Completed at `0c80ba0`: attempt history, partial usage and compact message handoffs. |
| [dogfood-autonomous-team-development](changes/dogfood-autonomous-team-development/evidence.md) | Completed at `6753128`: five-member trial and readable discussion history. |
| [enable-member-collaboration](changes/enable-member-collaboration/evidence.md) | Completed at `67d1735`: portable profiles, conversations, delegation, decisions and adapter qualification. |
| [route-tasks-to-team-members](changes/route-tasks-to-team-members/evidence.md) | Completed at `67d1735`: member identity, deterministic routing and pinned assignments. |

## Historical proposals

These record earlier iterations, not work to resume or contracts to copy wholesale into `specs/`:

- `establish-local-control-loop`, `complete-bounded-autonomy`: local execution, decisions and recovery evolved; the old backlog, mission and discovery commands were replaced.
- `enable-engineering-workflows`, `add-reviewed-workflows`, `track-review-findings`, `introduce-initiatives-and-task-dependencies`: repository-specific orchestration gave way to project skills and generic task dependencies. The [finance trial](changes/introduce-initiatives-and-task-dependencies/evidence.md#authorized-live-trial-personal-finance-tracker) exhausted its budget. Its open acceptance item is retired, not a pass.
- `add-bounded-ai-lead`, `configure-agent-workflows`, `configure-single-project`, `remove-legacy-runtime`, `simplify-operator-cli`: earlier configuration and leader-specific interfaces. Follow [the upgrade instructions](../docs/cli.md#local-control-loop) instead.

Archive accepted changes explicitly. Check for superseded requirements before syncing any historical delta.
