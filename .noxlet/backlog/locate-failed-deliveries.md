# Find the discussion behind a current delivery failure

Owner: cpo

State: evaluating · L10 r1 · CPO t10 · integrated into the development CLI

Origin: L10 t1 / discovery t2, 2026-12-29. Trial baseline including L05 and L06; `git diff -- src tests docs | shasum -a 256` = `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.

## Outcome and observed obstacle

Our [L07 exercise](l07/README.md) recommended the wrong task in both arms. That is a reason to check target selection, not evidence of a delivery mistake. Our leads retain IDs through keyed consultations; that can hide the cost of returning without receipts.

A newsletter coordinator returns after an editor's checks across three sections. Which failed questions need inspection, and which discussion should they open for each? **Before:** stopped `status --verbose` identifies both current failures by delivery, recipient and error, but links **0/2** to their discussion and original message. Same editor, same error. `report` retains three failed attempts, including one since answered. A failed attempt alone is a poor work list. **After:** from that status alone, point to the exact two messages, open their discussions for context and check effects before considering action. Leave the answered question alone. No resend, retry or restart to discover what happened.

## Reproduce on a disposable fixture

Use a fresh directory under `target/scratch` with empty sibling project, home and state directories. In the project set `noxlet.yaml` to `team: {editor: {instructions: Check the brief.}}`. Run each command there with the absolute `target/baseline/noxlet` (candidate: `target/debug/noxlet`) under `env -i` with `PATH=/usr/bin:/bin`, `HOME` and `NOXLET_HOME` set to the absolute home and state siblings, `NOXLET_OPENCODE` to the absolute `tests/fixtures/worker.sh`, `NOXLET_MODEL=test/fixture` and `NOXLET_TRUSTED_PROJECT` to the absolute project. Use bounded calls and always stop each supervisor on exit. Below `n` denotes that invocation. Retries are fixture setup only.

```sh
n thread Books --with editor
n thread Music --with editor
n thread Sports --with editor
n send --thread th1 Note
n start
n ask --thread th3 --to editor WRITE_ARTIFACT
n ask --thread th2 --to editor BAD_EXIT
n ask --thread th1 --to editor BAD_EXIT
n stop
n task retry x1
n start
n wait m2
n stop
```

Each ask is synchronous and expected to exit 1 (`worker_exit`); continue after each. `wait m2` succeeds. Hide receipts for the return. Count inventory only, excluding setup, subsequent reading of content and independent verification.

- **A:** `n status --verbose` then `n log --json`: two reads, one manual match by delivery ID. Use only currently failed IDs from status. Found exactly `x3 → th1/m4 @editor` and `x2 → th2/m3 @editor`; inspect `n thread show th1 --verbose` and `n thread show th2 --verbose` respectively. Four attempts; `x1 → th3/m2` succeeded on generation 2, reply m5. All three first generations failed. No missing data in this procedure.
- **B (separate replay):** after the same setup, `n task retry x2` while stopped, do not start. Status now links the queued x2 correctly but **0/1** current failures. Only x3 remains failed. The three discussion snapshots agree. The log contains 32 events including x2 requeued at generation 1: even the latest attempt alone can be misleading.

## Priority and acceptance

Prioritize one reversible display experiment over a retry recommendation or changing report history. [Queued inventory](identify-queued-deliveries.md) covers a different decision, before starting; [uncertain admission](recover-uncertain-submission.md) concerns missing task receipts. Here execution is known and the next inspection target is missing at the point of triage. No duplicate found in the [index](../../openspec/README.md). Preserve evidence of previous failures.

Require **one human operator `status --verbose` read, zero joins**: on the existing failed delivery rows, exact thread and source message alongside delivery, member, state and error, once each from the count snapshot. A: 2/2; B: 1/1. Zero wrong or extra links. Keep existing queued pointers separate, and exclude recovered deliveries, tasks and all other states from this addition. No new bodies, titles or action advice. Preserve plain status, both JSON forms, member responses, issue ordering and empty cases. Independently compare `thread show ID --json` for all three discussions and compare status JSON, report JSON and log JSON before/after repeated reads. Require unchanged state, attempts and events; zero launches or writes from inspection.

**Procedure-only alternative:** retain the two-read checklist. Even one `log` snapshot can be scanned for transitions in this fixture; this is not a two-command lower bound. Original failure receipts also give direct pointers. Prefer the display because it removes history reconstruction from current-state inspection, including after requeue. Revert to the checklist if boundaries fail or targeting gets worse.

## Disposition and dependencies

CEO r1 selected the local experiment after CTO m1 → m3 confirmed same-snapshot feasibility and COO m2 → m4 conditioned support on capacity for independent checks and closeout. No scope dissent. See [CTO t6 change](../../openspec/changes/show-failed-delivery-sources/proposal.md) and [technical evidence from t7–t9](../../openspec/changes/show-failed-delivery-sources/evidence.md).

## CPO t10 — returning coordinator replay

**Accept this local candidate for exact targeting.** Before and after replay I verified the `src tests docs` diff SHA-256 `d8609b0342069adf4313b3522a73c608b0abedf1b043d1d851879f82a5cdab26` and `target/debug/noxlet` SHA-256 `0121cbbf82bbc69a5dd269f391dc31a93cb6ead404759ee8f1d1907c07d0a334`.

I ran A and B in separate fresh fixtures, compared both binaries on each stopped state and selected targets from one candidate verbose status read per case, without receipts or history joins. I opened the selected discussions and checked all three `thread show ID --json` snapshots per case. Zero wrong, duplicate or extra links.

| Case | Baseline → candidate exact failed sources | Next inspection |
| --- | --- | --- |
| A | 0/2 → 2/2 | For x3 open `n thread show th1 --verbose` at m4 (Books); for x2 open `n thread show th2 --verbose` at m3 (Music). |
| B | 0/1 → 1/1 | Inspect only x3 at th1/m4. x2 appeared once at th2/m3 in the separate queued list. |

Both reports still had three attention entries. Neither failed list included the answered Sports question x1 (th3/m2, reply m5). Check context and possible effects before acting; no reissue or restart is needed to locate the questions.

Only the two IDs were added per failed row. Order, `@editor`, state and `worker_exit` remained intact. Plain status, both status JSON forms and empty delivery views matched baseline. Repeated reads preserved both status JSON forms, report, log and discussion snapshots byte for byte: four attempts each, 31 events in A and 32 in B, no new launches or observable state changes. Both supervisors stopped. For failed tasks and interrupted deliveries I rely on t8; member isolation and snapshot consistency rest on t9's code review, without a live member comparison or forced race.

**Next condition:** This scripted replay establishes lookup accuracy only. At the next authorized use without receipts, compare unaided returning operators against the checklist on correct targets, unnecessary reissues, corrections and lookup time. Defer more work if the checklist performs as well. No evidence yet of frequency, time saved, fewer mistakes or benefit outside this fixture. Recheck a changed candidate before carrying acceptance forward.
