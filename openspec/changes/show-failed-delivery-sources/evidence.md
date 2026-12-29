# L10 technical disposition — 2026-12-29

**Current disposition:** [Integrated into the development CLI](#integration-checkpoint). The trial notes below describe the pre-integration state.

**Pass for local product evaluation.** CTO t6 confirmed feasibility under CEO r1 after CPO t2 and COO t3 advice (m1–m4). Only human operator `status --verbose` adds source IDs to current failed delivery rows. The prior issues read discarded the original message ID after selecting the job prefix and omitted the thread. Both are on the same job; the fix uses the existing read transaction and needs no history lookup or change to stored state.

## Candidate and handoffs

- Trial HEAD `3c118264bc82cc2e93248155485969d34a1f310a` includes L05 and L06 locally. Initial `git diff -- src tests docs` was empty. Proposal, design, delta, tasks and index preceded assignment; `OPENSPEC_TELEMETRY=0 openspec validate show-failed-delivery-sources --strict` passed.
- Developer-1 t7 alone changed `src/supervisor.rs`, `src/ui.rs`, `tests/control_loop.rs` and `docs/cli.md`. CTO inspected the diff and froze `git diff -- src tests docs | shasum -a 256` at `d8609b0342069adf4313b3522a73c608b0abedf1b043d1d851879f82a5cdab26`. `target/debug/noxlet` SHA-256: `0121cbbf82bbc69a5dd269f391dc31a93cb6ead404759ee8f1d1907c07d0a334`.
- After t7, CTO issued separate keyed read-only assignments t8 (tester) and t9 (reviewer) without sharing verdicts and yielded once on both. Both verified the same freeze before and after. CTO checked both results, queue, report, diff and binary hashes on return. No candidate correction or worker retry. Six technical launches including three CTO turns on one slot. The final turn was still active at measurement; provider quota and operator allowance were unknown.
- Member report: CTO and reviewer used `niner/cx/gpt-6.3-astra#high`; developer-1 and tester used `niner/cx/gpt-6.2-sol` via OpenCode. No operator intervention was requested.

## Checks

**t7 — compiled CLI regression and build.** With `CARGO_NET_OFFLINE=true OPENSPEC_TELEMETRY=0`, `just --command cargo test --locked --test control_loop verbose_status_shows_only_current_failed_delivery_sources -- --exact` failed before production edits (both links missing), then passed after the fix. `just check` passed formatting, Clippy, 120 tests and 37 strict OpenSpec validations. `just --command cargo build --locked --bin noxlet` and `git diff --check -- src tests docs` passed.

**t8 — independent binary replay, pass.** Followed the [initiative](../../../.noxlet/backlog/locate-failed-deliveries.md) on fresh stopped fixtures. The baseline status-plus-log match worked. The candidate needed one verbose status read and zero history joins for inventory. All three `thread show ID --json` responses independently confirmed the sources in each case.

| Case | Baseline verbose | Candidate verbose | Countercase |
| --- | --- | --- | --- |
| A | 0/2 | 2/2: `x3 → th1/m4`, then `x2 → th2/m3` | Recovered `x1 → th3/m2` absent; reply `m5` was not a source. |
| B | 0/1 | 1/1: `x3 → th1/m4` | Requeued `x2 → th2/m3` appeared once in the existing queued inventory. |

No wrong or extra links. Both retained `@editor`, `worker_exit` and order. After accounting for project identity, only the two IDs differed on each affected row. Empty views, a failed task and an interrupted delivery matched baseline. No added titles, bodies or advice. Three repeated reads per fixture preserved plain status, both status JSON forms, report, log and discussion snapshots. Four attempts and four acknowledged launches per replay; 31 events in A and 32 in B. No added launches or events from inspection. The first B probe assumed incorrect queue indentation; fresh replays passed on both binaries. Tester confirmed nested supervisors stopped and scratch cleanup.

**t9 — independent static review, pass.** No blockers. Traced original identity in `src/conversation.rs`, preservation on retry, the read-only counts and issues transaction in `src/supervisor.rs`, operator flags in `src/cli.rs` and rendering in `src/ui.rs`. Only a non-null delivery in current `failed` state under the verbose gate qualifies. Member status has its own query in `src/member.rs:199–217`. No change to dispatch, authority, persistence, lifecycle or protocol. The reviewer suggested comparing discussion snapshots around repeated reads; t8 did this in both cases, although the permanent regression checks status, report and log only.

## Limits and next owner

Member isolation and consistency under concurrent transitions were checked by code inspection, not a paired member replay or forced race. No low-level write instrumentation or terminal-width trial. Longer rows may wrap. No operator time savings or reduction in accidental repeats demonstrated. No migration or restore is needed. Hold on any change to the candidate until both independent checks pass again. CEO routes this freeze to CPO for product judgment and COO for operational review. The status-plus-log procedure remains viable. No integration or release decision.

## External operator closeout

[CPO t10 accepted](../../../.noxlet/backlog/locate-failed-deliveries.md#cpo-t10--returning-coordinator-replay) this exact [four-file patch](candidate.patch). The operator reproduced the three failures with a local fixture, recovered x1 and compared old and new binaries on the same stopped state, then requeued x2 and repeated inspection. Verbose failed rows matched the SQLite jobs exactly: x3/th1/m4 and x2/th2/m3, then x3/th1/m4 only. x2 moved to the queued list. Repeated reads preserved the database file hash, plain status, both JSON forms, all three discussions, report and log (31 then 32 events, four attempts). No false source, new launch or blocking review finding.

The operator's first `just check` passed the new regression but failed the existing `single::effort_requires_adapter_support_before_launch`. The isolated test and a full rerun passed on the same files: formatting, Clippy, 101 control-loop tests, 19 project tests and 37 strict OpenSpec validations. The transient failure's cause is unknown.

The patch is not applied in the main working tree. Reconstruct in a separate copy of the schema 18 working files: apply L05, refresh only L06's unchanged `NOXLET_HOME` paragraph context in `docs/cli.md` from schema 17 to the current paragraph, then apply L06 and L10. Verified byte-for-byte reconstruction across all six affected files. Original patch artifacts are preserved. See [L10 accounting](../adopt-independent-handoffs/evidence.md).

## Integration checkpoint

The operator authorized local integration after acceptance. Verified the three original SHA-256 digests, then applied [L05](../show-task-prerequisites/candidate.patch), [L06](../show-queued-deliveries/candidate.patch) and [L10](candidate.patch) in that order over the schema 18 working files at `356fe00`. Only the unchanged context paragraph described above needed refreshing in memory. The combined six-file diff had SHA-256 `b5af776a4a6f3a721d6f71216a4c86e1c1f2a9ba3380a159ec1fd94d708ef736`. The applied files matched the isolated reconstruction byte for byte. The original patches remain historical inputs; do not apply them again.

All three CLI regressions passed together: direct prerequisites after completion and shutdown, ordered queued delivery pointers, and current failed delivery sources before and after requeue. Reviewed the separate member dispatch, read-only status transaction and result identity against `REVIEW.md`. No authority, schema or scheduling change from the three patches. An independent export of the staged checkout without personal configuration or `ref/` passed offline `just check` (formatting, Clippy, 101 control-loop tests, 19 project tests and 37 strict OpenSpec validations) and the 24-launch scripted company rehearsal. This is local integration, not publication or a new human evaluation. The blind L05 comparison remains open.
