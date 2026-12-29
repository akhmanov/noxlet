# Bounded autonomous cycles · proposed architecture

## Context

[L10](../adopt-independent-handoffs/evidence.md) verified one externally initiated company cycle. [The offline baseline](evidence.md) shows why repeating a root on a timer does not bound a series. `store::wake_due` checks the last root's state; `collaboration::remaining` accounts for a single root. A root can finish while its children still need attention.

**Operator choice:** the coordinator selects and initiates the next cycle within the granted objective. No approval between routine cycles. Integration of a candidate and publication are distinct operator decisions. For this repository the Founder is the operator and CEO is the coordinator. Other projects can name any eligible member.

## Goals / Non-Goals

One instruction should support a week of useful work with no scheduled model polling. A disconnected operator can recover the objective, cycle chain, costs, results, open decisions and next action. No agents run without an active supervisor. This first version has no automatic OS startup, external notifications, nested series, parallel cycle roots, autonomous merges or remote effects. It does not interpret prose as proof of quality or promise a monetary limit.

## Decisions

### 1. Extend the existing supervisor

Use the existing project lock, SQLite transactions, jobs, member commands, decisions and adapter ownership. A loop inside a long-lived CEO process would occupy a slot and lose its plan on restart. An external cron job would race operator actions and duplicate accounting. Keep the durable intent in SQLite and let the existing admission loop reconcile it. Fixed `--every-minutes` still means repeat the same brief; a bounded series advances only on a committed coordinator choice.

Proposed CLI sketch, **not available today**:

```sh
noxlet cycle create --key week-01 --to ceo --for-hours 168 --max-runs 120 \
  --report-every-hours 24 --body-file objective.md 'Improve recovery after interrupted work'
noxlet cycle show c1 --json
noxlet cycle pause c1
noxlet cycle resume c1
noxlet cycle report c1 --after 2
noxlet cycle cancel c1
```

`create` validates positive finite bounds, pins the coordinator and objective, starts the deadline at acceptance and returns `c1`, `th1`, `t1` and UTC expiry. One stable project-local operator key identifies a submission. Exact replay returns the original receipt even after closure; different parameters conflict. Creation while stopped persists intent without starting a process. Only operator mode can create, pause, resume or cancel. Changes to objective, owner, allowance or expiry require a new grant. No automatic renewal.

### 2. One chain of ordinary roots

```text
operator grant → first root → child tasks / messages / answers / returns
                      │
               fenced root exit + tree settlement
                      ├─ next → due → next root (same grant and thread)
                      ├─ defer → one future review, if still authorized
                      ├─ finish → final local report
                      └─ failure / ambiguity / unresolved work → hold
```

Proposed member surface on the active coordinator root only: `cycle next --key K --body-stdin TITLE`, `cycle defer --key K --after-minutes N REASON`, `cycle finish --key K REASON`. Each is a terminal staged disposition with a concise outcome supplied separately via `--summary-stdin` or `--summary-file` (only one stdin consumer). Use existing `yield` for intermediate work and `decision request` for a reserved choice while the root is still active. A valid ordinary completion without a next intent closes the series after settlement; never infer a next action from free text. `defer` is a single explicit future review with a positive delay before expiry; it costs a normal launch. If no useful next check exists, finish. No idle heartbeat.

The supervisor derives series, root and generation from the claim. A child, delivery, stale caller or synthesis-only attempt cannot schedule a successor. `next` goes to the same coordinator, never a caller-selected replacement. Key replay after receipt loss returns the same staged choice; a conflicting second disposition is refused. Recheck scope, deadline, remaining capacity and revision at commit and at dispatch. Invalid stream, lost process, changed revision or failed exit cannot advance. Fenced success stores the result and continuation as one transaction, not a second CLI submission.

**Settlement** means the root succeeded and every descendant task and delivery is terminal, with no pending decision, unresolved reconciliation or unhandled failure. A failed descendant requires explicit operator disposition or recovery before advance. A historical failed attempt followed by successful recovery is still reported. Other roots in the same project neither satisfy nor block settlement except through existing project-wide safety or resource controls. Do not retry a predecessor after its successor is admitted. A withheld or closed series must not strand eligible work in the ordinary claim path.

### 3. Persistence and resource invariants

| Record | Durable facts | Constraint |
| --- | --- | --- |
| Series | operator key and fingerprint, pinned objective/assignment, thread, expiry, launch ceiling, cadence, state and hold reason | Unique operator key per project; immutable grant |
| Cycle | series, ordinal, root, predecessor, summary, committed disposition, next brief or review time | Unique root and `(series, ordinal)`; at most one successor per predecessor |
| Report | series, sequence, event cursor, period, known counts and latest accepted summary | Unique `(series, sequence)`; one terminal snapshot |

Join every job by `coalesce(jobs.root,jobs.id)` to its cycle. Child tasks, consultations, addressed deliveries and retries use the original root. A thread ID alone never conveys budget or access. Keep the existing per-root limit. Enforce the stricter of local headroom and series headroom on every path that creates work, reserves a return, retries, claims or dispatches. A grant cannot create a route, project-tool permission or new recipient.

```text
headroom = grant − charged generations − outstanding reservations
```

Count each positive `(job, generation)` at durable launch intent, including failed launches, retries and resumptions; never count a generation-zero approval placeholder. A crash before acknowledgement keeps the charge and blocks ambiguous replay. Show acknowledged launches and uncertain attempts separately. Reserve once per queued, waiting or blocked job, once for a running caller's promised return, and once for a committed successor not yet materialized. Convert reservations into charges or replacement reservations atomically. Do not subtract the same reservation twice. No charge for reports, a refused operation before intent or elapsed idle time. No automatic refund after intent. A key replay does not reserve again.

Example: with four launches left, claim the coordinator (three free). Two children and one return reserve all three. Both children may run and the coordinator can close. A fifth launch or a successor must be refused; the final report still appears. A child that needs a new return must first obtain capacity. A project may have unrelated work; the series cap is not a project or subscription quota.

Zero **unreserved** headroom prevents new promises, not execution of already funded jobs. Exhaustion means the final charge consumed the ceiling and no reservation remains. The per-root setting must still fit a cycle: this repository's default of 13 would not fit L10's 18 launches, even under a 120-launch weekly grant. Only the operator can raise that limit before admission.

### 4. Admission, stopping and recovery

At `jobs::claim`, under the existing immediate transaction, check owner, pause, cooldown and reconciliation, reconcile eligible series, then claim at most one job. Materialize a due successor together with its unique cycle record, predecessor link, reservation transfer and events. Re-read state on every turn. Repeated wakes or a crash after commit find the same queued job. No held series job can bypass those checks through `eligible_jobs`. Recheck immediately before spawn; serialize authorization against cancellation and treat an already admitted generation as in flight. Never hold a SQLite transaction across a process launch.

| Condition | Admission and recovery |
| --- | --- |
| Series pause or project pause | No new claims in scope; running work may settle. Resume rechecks all constraints and never extends the deadline. |
| Operator question | Keep the current root and return reservation. Answer offline using the existing revision-bound decision. No successor until the root and tree settle. |
| Cooldown, lost owner, uncertain write | Preserve the existing global fences and exact-generation reconciliation. No fallback route, automatic retries or new series to bypass a hold. |
| Expired, cancelled or exhausted | No new launches or successor; freeze queued work with an explicit reason, preserve evidence and allow already admitted work to drain under normal timeouts. Finalize once in-flight effects are resolved. Project `stop` remains the immediate interruption control. |
| Restart after downtime | Retain UTC expiry and remaining allowance. Reconcile ownership first, coalesce missed reports into one catch-up, admit at most one due review. Never invent work for elapsed intervals. |

The deadline is an admission cutoff, not a guarantee of process termination at that instant. Use one durable UTC reference per transaction. Clock regression must hold automatic progression until the operator can confirm time. Graceful close cannot release ambiguous writes. The existing trusted same-user worker boundary is not OS isolation: use an isolated workspace with no remote credentials for unattended engineering; broader authority requires separate enforcement.

### 5. Reporting and work selection

While supervision runs, emit a local progress snapshot on the configured cadence, on a hold and once at close. Due reporting runs independently of free worker slots and never invokes an adapter. Use project event sequence for replay, not wall-clock order. A stopped `cycle show` derives overdue and expiry status without writing. On restart a single catch-up identifies the missed span. Reports include cycle IDs and outcomes, charged/acknowledged/reserved/remaining, incomplete measurement coverage, open decisions, unsettled work, next check and expiry. `cycle report --after N` reads committed snapshots in order. Never expose raw trace contents or cross-root information to unauthorized members.

The coordinator receives an objective, latest outcome, unresolved IDs, allowance and next report time. It selects a ready item, assigns work, checks acceptance and records the alternative before staging the next brief. The runtime does not parse a backlog file. In this repository the team keeps its normal initiative and OpenSpec workflow, preserves unintegrated candidates and avoids overlapping writes. A later cycle may use an independent workspace or read-only work; it must not silently build on an unaccepted revision. Missing useful work is a reason to defer or finish, not an instruction to spend the grant.

## Risks / Trade-offs

Conservative intent charging can leave unused capacity after a pre-spawn crash. One active root per series favors auditability over throughput. Counters do not represent provider spend. An always-on machine, notification transport, enforcement against hostile same-user tools and automatic release are separate problems. Verify with a deterministic clock and fixture workers before asking for a bounded live pilot.
