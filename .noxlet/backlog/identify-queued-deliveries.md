# L06 — Identify queued messages across discussions before starting work

Owner: cpo

State: evaluating · CPO t15 · L06 r1 after r2 · integrated into the development CLI

Priority: first and only proposed L06 outcome · t1/th1, discovery t2

## Origin and objective

Our own one-slot handoff used two questions (m1, m2) and resumed with correlated replies (m3, m4). Knowing which work belongs to which request matters when calls are bounded. Our supplied history and trained coordinators make a complete handoff look easier than it may be elsewhere. This is motivation, not an observed mishap. The [operator guide](../../docs/operator-guide.md#4-delegate-once-and-follow-through) calls for checking unrelated work before a project-wide start.

A library coordinator returns to check which messages are queued for whom before seeking permission to start. **Before:** status says `3 queued` and suggests starting, without identifying even one delivery. The coordinator must reconcile two discussions even with all receipts. **After:** one read identifies each queued delivery, its discussion, source message and recipient. This lets the coordinator spot work outside the intended discussion and open only the necessary context. Queued does not mean eligible, authorized or certain to run. No unintended execution was observed.

## Reproduction and shortest path

Observed on local HEAD `6dcb8ed04286017db78e4852003739fb373b044d`, clean product diff, frozen binary SHA-256 `8670e7fbb5fe3056cc2a0b72c0f25e0a70b2ef8a1df83cf9b2c769b94e02632e`. L05 prerequisite links are already present. From checkout root use a fresh directory per arm; for candidate replay substitute `target/debug/noxlet` and record HEAD and `git diff -- src tests docs | shasum -a 256`. Never start supervision in this comparison.

```sh
root=$(pwd -P)
bin="$root/target/baseline/noxlet"
base=$(mktemp -d "$root/target/scratch/library.XXXXXX")
mkdir "$base/home" "$base/state" "$base/project"
cd "$base/project" || exit 1
cat > noxlet.yaml <<'YAML'
limits: {concurrency: 1}
team:
  editor: {instructions: Check the library bulletin.}
YAML
n() {
  env -i PATH=/usr/bin:/bin HOME="$base/home" NOXLET_HOME="$base/state" \
    NOXLET_OPENCODE="$root/tests/fixtures/worker.sh" NOXLET_MODEL=test/fixture \
    NOXLET_TRUSTED_PROJECT="$base/project" "$bin" "$@" </dev/null
}
n thread 'Book swap'
n thread 'Reading club'
n thread 'Poetry night'
n thread 'Author talk'
n send --thread th1 'Room A confirmed.'
n send --thread th2 --to editor 'Check the Friday date before printing.'
n send --thread th3 'Room B confirmed.'
n send --thread th4 'Date under discussion.'
n send --thread th2 --to editor 'Check the time too.'
n send --thread th3 --to editor 'Check the venue.'
n send --thread th1 'Confirmed.'
n send --thread th4 'Pending.'
```

Give both arms all receipts and known discussion IDs for free. Count CLI invocations to recover the current inventory, excluding setup and separate verification reads. Baseline: `n thread show th2 --json`, `n thread show th3 --json`; take only `queued` deliveries and attach the enclosing discussion ID. `--verbose` instead of JSON also works. **Two reads, one manual combination of two lists**, 2 + 1 = 3, no errors or corrections. A separate `n status --json` confirms stopped state and project total if needed; do not charge that third read to the minimum. Without receipts `n log --member editor --json` locates the two discussions here, then the same two reads. Send events and receipts lack delivery IDs and current state. A script can combine calls but still reads both discussions.

Checked all four discussions: exactly `(x1, th2, m2, editor)`, `(x2, th2, m5, editor)`, `(x3, th3, m6, editor)`, generation zero. Five unaddressed posts have no deliveries. `thread list --json` shows two messages in each discussion. `task list --json` is empty; so are `report --json` tasks, attention and attempts. Plain, verbose and both JSON status variants give counts only. No pending decisions or workers, last event 12, stopped before and after reads. Counting messages, guessing xIDs from mIDs or equating empty report with no queued work fails here.

## Acceptance, advice and disposition

Prioritize a small read-only experiment: **one operator `status --verbose` read, zero cross-discussion joins**, all three tuples exactly once with the matching count, no corrections or guessed links. Compare to the same checklist above. Verify separately against `thread show --json`, before/after status, report and log. Require unchanged queue, events and attempts. No extra lookups for inventory; reading content remains a separate step. Test same-message fan-out, queued tasks and nonqueued deliveries as distractors, empty queue, deterministic complete output and no added bodies. Preserve default status, both JSON forms, member behavior and all execution rules.

- CTO m1 → m3: current jobs already carry the identifiers. A verbose human-only view within the existing status snapshot is feasible; omit an empty section. No new contract or stored state needed.
- COO m2 → m4: charge neither arm for locating known discussions. Two reads are a credible low-cost fallback. One slot looks sufficient for the estimated 12–15 further launches including resumptions, subject to elapsed time. CEO should recheck before work and rework, preserving correction margin, offline `just check`, independent testing and review on the identical candidate, CPO replay, COO evaluation and CEO close. Defer if those cannot fit.
- Checked [change index](../../openspec/README.md) and local intake. [Thread readability](../../openspec/changes/dogfood-autonomous-team-development/design.md) covers a known discussion; [queued question](resume-queued-question.md) covers trust and retrieving an answer; [next-day continuity](../../openspec/changes/resume-work-next-day/evidence.md) left no queued deliveries. None inventories the stopped project. No duplicate found.

Keep the checklist for a single known discussion or if one existing read suffices. For two discussions even perfect receipts do not verify current membership. Waiting while stopped supplies no new information; starting changes the condition under review. Reject a dashboard, new machine contract or automatic start.

## CPO replay and verdict · t15

**Accept r1 for this local candidate only.** Before and after the replay I verified HEAD `6dcb8ed04286017db78e4852003739fb373b044d`, product diff SHA-256 `f7a2c815ab4efcfa798786bc8d06b2e5e102dd02dca93bbf47f8a5f02cc15ca2` and `target/debug/noxlet` SHA-256 `f29c6de3de4370d8fffa2fec8cdb587f388603cd95bc9aa86e2dd6a424079ad2`. These match the [renewed technical checks](../../openspec/changes/show-queued-deliveries/evidence.md#renewed-technical-disposition--t114) after the r2 test correction. I relied on t13/t14 for the wider regression and scope checks.

I repeated the setup above in a fresh stopped project. With receipts supplied and setup and verification excluded, the t2 checklist took **2 reads and 1 manual join**. The coordinator can now see both th2 requests and the separate th3 request in **1 `status --verbose` read and 0 joins**. It reported `3 queued` and exactly `x1 · th2 · m2 · @editor`, `x2 · th2 · m5 · @editor`, `x3 · th3 · m6 · @editor` in that order. All four discussion records independently agreed. Zero omissions, extras, duplicates, wrong links, command errors or corrections. No titles or bodies appeared.

Before and after that read, plain status, both JSON status forms, JSON report, log and all four JSON discussion details were byte-identical per command. The two JSON status forms also matched each other. Neither plain nor machine status listed pointers. Supervision stayed stopped, with three queued deliveries at generation zero, 12 events, no tasks, workers, pending decisions or attempts. I removed the scratch project.

This establishes a shorter inventory lookup. It does not establish unaided discovery, time saved, errors avoided or demand outside this simulated library return. Revisit if an unaided operator misses the view, still needs both discussions to decide, or a large queue makes the list hard to use. Live queue changes and large inventories were not tested. No release decision.
