# L11 cycle 1 — technical disposition

For the local development replay of both L11 views on top of the L12 inventory fix, see the [cumulative verification](../show-decision-task-source/evidence.md#local-development-replay-after-l12).

**Pass for local product acceptance on this revision.** CEO decision r1 selected the [returning operator case](../../../.noxlet/backlog/identify-task-notes.md). CTO t5 found that the operator query omitted the task scope stored with each post. The change reads it from the same snapshot only for verbose human display. This removes a second read and manual event matching from the exercised case. The label is historical; it does not establish receipt, use, approval or relevance to a later revision.

## Revision

Base `3e96eb199abc2924cee8ce8093373aca4d9d0ef4`, schema 19. Product identity uses `git diff -- src tests docs | shasum -a 256`; binary identities use `shasum -a 256`.

| Item | SHA-256 |
| --- | --- |
| Starting product diff | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| Frozen and final product diff | `235629468be15bbf17bb8bc8fa46d5f19d3feaeb16058f406759eb403ba0d0f5` |
| `target/baseline/noxlet` | `5514dda49c4f14f1f5277b2d5c9f80935427bab113571db9b98f47c69ff3df1b` |
| `target/debug/noxlet` | `d15b3ed6d6085e995d8a12b6be11f4688c32465847c9cdf766c0b716f72ade83` |

## Verification

- **Developer-1 t6**, sole product writer, after strict change validation: `CARGO_NET_OFFLINE=true OPENSPEC_TELEMETRY=0 just --command cargo test --locked --test control_loop conversations::verbose_thread_shows_only_recorded_task_targets -- --exact` failed before production edits because scoped messages lacked labels. It passed after the fix, including identical sibling titles, repeated correction text, a scoped question and a synthetic unscoped reply. Focused sibling isolation, addressing and history authorization checks passed. Built with offline `just --command cargo build --locked --bin noxlet`.
- **Tester t7**, independent stopped comparison: used two fresh discussions with two assignments each. Sent the two time corrections with an ordinary post between them, reversing only the targets in the second case. Read each verbose discussion before comparing message IDs with `message.sent` events. Baseline: 0/4 explicit links. Candidate: 4/4 correct in one read per case. Neither added false labels, including on text resembling a label. Unscoped-only verbose output, default text, JSON and combined verbose JSON matched byte for byte. Addressed questions retained recipients and delivery details; a pseudo-terminal check preserved attribution. Repeated reads left status, events, report and worker list unchanged, with zero attempts. Invalid thread and task refusals matched.
- **Reviewer t8**, independent source review: no blockers. The operator branch in `src/cli.rs` gates scope on verbose and non-JSON. `src/conversation.rs` reads the nullable post scope without joining current instructions or changing the shared decoder. `src/ui.rs` preserves recipients and reply links in both layouts. Member history and revision filtering, persistence and dispatch are unchanged. No state transition or migration requires upgrade or restore.
- **CTO t5** inspected the five product files and verified the freeze. Both independent checks were keyed separately and joined in one wait; each confirmed the same product and binary before and after. Member reports show one acknowledged attempt each for t6, t7 and t8, no retries. No corrective round. `CARGO_NET_OFFLINE=true OPENSPEC_TELEMETRY=0 just check` passed formatting, Clippy with warnings denied, 115 control-loop and 19 project tests (none ignored), and 39 strict OpenSpec validations. The gate included sibling isolation, authorization and fixture reply correlation. Product and binary hashes still matched after the gate.

## Limits and handoff

The stopped comparison did not generate live replies or directly exercise member context. Narrow wrapping of a scoped question with a reply and an instruction edit after posting were not separately probed. The comparison establishes attribution, not frequency, time saved or fewer duplicate corrections. CEO owns the handoff to CPO for separate product acceptance. A changed candidate requires both independent checks again. No publication decision.
