## Context

**Mission:** Build an autonomous AI company that continuously develops, releases and improves Noxlet using Noxlet itself, making the same organizational capabilities available to anyone.

The [current checkout](../../../noxlet.yaml) has seven members. Its coordinator delegates sequentially without project tools. The [first trial](../dogfood-autonomous-team-development/evidence.md) used all 13 launches, seven of them coordinator runs. A timed-out developer had already changed files. The [first-result trial](../verify-first-model-result/evidence.md) also needed an operator correction after both specialists missed a public field name. These are reasons to measure coordination and independent acceptance, not to assume more agents will help.

The [runtime](../../../ARCHITECTURE.md) owns task state, limits, authority and delivery. A member can inspect its contacts, delegate, communicate and record choices; it does not have the operator's project-wide queue and report interface. `ask` is a conversation, not an assignment from which to delegate work. The [proposal](proposal.md) uses existing mechanisms to find the next real limitation.

## Goals / Non-Goals

**Goals:** Give the Founder one outcome to request. Let leaders question the organization, pick a problem, produce an independently checked candidate and explain decisions, costs and remaining dependencies on the operator. Make the first cycle repeatable from durable records, including after a stop.

**Non-Goals:** No permanent external planner, built-in corporate hierarchy, automatic staffing, real provider calls by default, autonomous publication or controller replacement. This change establishes the organization and rehearsal; it does not prescribe or implement the team's first product change.

## Decisions

### 1. Delegate outcomes to a federation

The Founder owns the mission, resources and limits on authority. `ceo` replaces `nox` as the default recipient, owns objectives and settles cross-team disputes. Direct assignments and consultations avoid routing every handoff through `ceo`. No separate project manager. Leaders must be able to disagree with the Founder and revise the initial organization on evidence.

| Accountable lead | First responsibility | Specialists available on demand |
| --- | --- | --- |
| `ceo` | Company health, strategy, brief to Founder | Consult the other three leads directly |
| `cpo` | User outcomes, discovery, product priorities, roadmap and evaluation | `researcher`, `ux`, `onboarding` |
| `cto` | Technical health, delivery, independent checks, integration readiness | `architect`, `developer-1`, `developer-2`, `tester`, `reviewer`, `release` |
| `coo` | Subscription capacity, interventions, process experiments and shared learning | Consult the affected owners; propose staffing changes to `ceo` |

Resolve all thirteen identities, initially use only the four leads, `developer-1`, `tester` and `reviewer`. A roster entry neither schedules a run nor reserves capacity. Activate specialists only for a stated need. Both developers have the same baseline competence; the assignment selects relevant skills and project knowledge. Start with one writer per candidate. Add a second writer only on a separate worktree with a known base and integration owner. More concurrency alone cannot isolate edits.

`cto` delegates engineering, `cpo` delegates research, and leads consult peers without recursive delegation. `tester` and `reviewer` evaluate the same revision independently in fresh contexts; neither edits the candidate. Start with per-task execution elsewhere unless measured continuity justifies a persistent session. Technical sessions are disposable. Give tool-free recipients the facts they need in the assignment or explicitly loaded skill; only authorized project workers can inspect files. A read-only instruction is not an OS restriction.

### 2. Separate decision ownership from permission to act

One person or member owns each decision. Local, reversible choices stay with the specialist. For shared decisions, consult affected parties and experts, record material dissent, alternatives, rationale and conditions for reconsideration, then decide without requiring consensus (Advice Process). Commit to the decision until new evidence or a boundary violation warrants review. Escalate unresolved cross-team conflicts to `ceo`; escalate reserved decisions to the Founder. A missing required consultation is a visible dependency.

| Risk | Decision and minimum evidence |
| --- | --- |
| R0: small local edit | Specialist, focused automatic checks |
| R1: ordinary product change | `cto`, checks, independent verification and review; `cpo` accepts the user outcome |
| R2: incompatible or high-impact behavior | `cto` consults `ceo` and affected leads; add architecture review, expanded acceptance and relevant upgrade/restore rehearsal |
| R3: mission, increased resource ceiling, new access or changes to the team's own authority | Founder decision before the reserved action; continue unrelated work |

The author proposes risk; independent review can raise it. Apply the higher requirements before proceeding. A recorded decision, risk class or role name grants no access. Current [repository rules](../../../AGENTS.md) and [release policy](../../../CONTRIBUTING.md) govern actual effects. A version-tag push can publish a release. Stop at a reviewable candidate for this trial. Enforce restrictions at the operation boundary, outside editable instructions.

### 3. Keep knowledge in one place per purpose

| Source | Owner and contents |
| --- | --- |
| `.noxlet/company/` | Founder: `CHARTER.md` and reserved limits in `AUTONOMY.md`; CEO: `GOVERNANCE.md`, `ORGANIZATION.md`, `OBJECTIVES.md`; COO: lightweight operating procedures |
| `PRODUCT.md`, `ROADMAP.md`, `ARCHITECTURE.md` | CPO owns product direction and sequence; CTO owns engineering invariants. Link existing decisions rather than copying all context. |
| `.noxlet/backlog/` | One Markdown record per initiative with one owner. GitHub Issues are external signals. Link source, evidence, objective, expected outcome, priority, dependencies, acceptance and evaluation. |
| OpenSpec | One or more separately proposed changes for a selected outcome; deltas and checklists define the deliverable. Use the [change index](../../README.md) to distinguish active work from history. |
| Noxlet | Tasks track attempts and results, threads hold advice, decisions explain choices, reports measure work. Reference IDs with their project/trial; never mirror the queue in Git. |
| Git and owning change evidence | Exact base and candidate, observed checks, intervention ledger and remaining gaps. Keep credentials, raw conversations and local routes out of shared artifacts. |

Keep identity, mission, professional stance, responsibilities, authority, contacts, initiative, escalation and success criteria in concise member instructions. Procedures live in skills: bootstrap, strategic planning, product discovery, backlog management, engineering management, operational review, advice and executive briefing. Reuse existing OpenSpec, `ponytail`, `noxlet-review` and `project-memory` skills. Keep `company-operator` external to the worker catalog. Let the leads refine procedures and expertise after measuring use.

### 4. Use continuous flow with strategic reviews

Start with dogfooding and also examine users outside software development. Any member can surface an observation. `cpo`, `cto` and `coo` triage product, technical and organizational work respectively. Merge duplicates, reject weak ideas with reasons, research uncertainties or prepare a bounded initiative. Prioritize data loss, duplicate execution and authority failures, then strategic blockers and demonstrated user value. Prefer an instruction or skill change when sufficient. A recurring cross-domain limitation is a candidate for a runtime proposal.

Start with one active implementation. Finish pending verification before adding work. Scale only when independent ready work, isolation, verification capacity and subscription headroom justify it. Use direct tasks for self-contained work, `--after` for known successful prerequisites and delegation when the next step depends on judgment. Choose focused checks for small changes and full review for larger risks. Recheck corrections against the new revision. Distinguish readiness, integration, release and observed impact. Reopen or revise an initiative if the outcome falls short.

Use lightweight objectives, reviewed on outcomes and periodically rather than fixed sprints. Initial **targets**, not acceptance claims: substantiate five opportunities; deliver three independently verified improvements; reach one release candidate from discovery; develop two independent changes concurrently; remove one operator dependency; measure one process experiment; sustain 24 productive hours without unplanned Founder intervention. Count completed useful work and failed attempts; an idle clock or more launches alone earns no credit.

### 5. Bootstrap with a bounded external operator

Use the [trial controls](../../../ROADMAP.md#first-team-trial): a pinned controller outside the candidate build, disposable checkout, fresh `NOXLET_HOME` and fixture workers first. The external operator (initially OpenCode) supplies a sanitized baseline, available authority, permitted files, run ceiling and stop conditions. Use one Founder brief, not necessarily one root job. Count every root, child, retry, consultation and resumption against an explicit trial allowance; per-root limits do not bound a series of roots. Use local subscription profiles. Stop on exhaustion or ambiguous execution. Missing usage is unknown; neither a zero reported cost nor a launch count establishes quota remaining.

| Mission | Required result |
| --- | --- |
| Understand yourself | Four independent assessments before synthesis: strategy, product, engineering and operations. Identify evidence, uncertainty and challenges to our design. |
| Design your future | Leads consult; CEO explains goals, competing priorities, rejected options and the first owned initiative. Do not prescribe triggers as the answer. |
| Deliver value | Team defines scope and acceptance in a separate change, produces a local candidate, checks it independently and reports the disposition. If blocked, name the precise missing prerequisite. |
| Improve yourself | COO compares a concrete process change against a baseline on comparable work, records quality, elapsed time, launches, rework and interventions, then adopts or reverts it. Pending comparisons stay open. |
| Become autonomous | Rank remaining operator dependencies by consequence and frequency; propose the next experiment or wait when no useful authorized work exists. |

The operator can provide infrastructure, submit bounded phases, relay missing state and verify independently. Log every assisted step, including planned scaffolding; never silently supply priorities, acceptance criteria, fixes or favorable conclusions. A substantive rescue invalidates an intervention-free claim. The executive brief links outcomes, evidence, dissent, blockers, requested Founder decisions and what comes next.

### 6. Reconcile before resuming

Before each phase record the trial identity and intended outcome. Link returned task, thread and decision IDs and the candidate revision. After a stop inspect committed tasks, attempts, decisions and actual files before queuing more work. A lost receipt can mean a submission succeeded. Recover the matching work; if ambiguous, stop for reconciliation. Never replay a completed phase, blindly retry a timeout or accept a modified candidate on worker status alone. Verify process exit before stopped reconciliation of the exact generation. A fresh trial is not a continuation of lost state.

### 7. Let the company earn further autonomy

Progress from supervised work to proactive operation, parallel delivery, autonomous releases and self-improvement. Each step needs independent evidence. The following are future directions, not configuration keys or prerequisites for bootstrap:

- Hybrid triggers: schedules and existing events first, then custom events, state conditions and external inputs. Require visible causes, deduplication, bounded cascades and idle behavior. Keep known task order in dependencies. Today's recurring task repeats only after success; it cannot supervise its own failure.
- Consider native goals and initiative tracking only when Markdown and links demonstrably fail. Keep the product useful for other organizations.
- Target development → preview dogfooding → stable distribution. The release owner evaluates readiness. Controller adoption is a separate decision requiring a stopped-state backup, isolated rehearsal, independent health checks and a matching binary/state rollback path.
- OpenCode for strategy and initial operation, GitHub for feedback and delivery, Telegram for future conversations, briefs and correlated Founder decisions. A notification alone is never authorization.

## Risks / Trade-offs

- **Leadership overhead** → compare delegation with direct assignment and count launches per accepted outcome. Keep specialists idle until needed.
- **Self-generated busywork** → require evidence, allow rejection and idle outcomes, and evaluate changes against the original problem.
- **Shared subscription or workspace interference** → start sequentially in isolation and stop at the agreed allowance; no speculative quota or model fallback.
- **Scripted success mistaken for autonomy** → report configuration readiness, fixture mechanics, live judgment and independent acceptance separately.

## Migration Plan

Inspect pending work and local route overrides before replacing the checkout roster. Finish or retain old work under its original configuration; stop before changing the team. Update current examples, guide operators to remap ignored `noxlet.local.yaml` entries and saved preferences, and validate a fresh isolated candidate. Do not rewrite personal settings, old queues or trial evidence. To roll back, stop the candidate and return to the previous checkout, matching controller and original state.

## Open Questions

Measure which operator intervention limits useful progress first, whether lead session reuse earns its context cost and when an additional writer actually shortens delivery. The Founder supplies the available subscription routes and trial ceiling before any live run.
