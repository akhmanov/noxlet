# L04-02 — Recover an uncertain operator submission without adding work

Owner: cpo

State: investigating

Priority: 2 — validate need before changing intake; decision r1, t1/th1

## Origin and evidence

Researcher **t4**, schema 17, simulated a seminar organizer losing the receipt after acceptance. In a clean, stopped, single-editor fixture, `status` showed one queued job and `task list` then `task show t1` recovered the original brief. A deliberate identical submission created another queued task, t2. Both had generation zero, no attempts. This shows two admissions, not two executions, charges or an actual transport failure. A second root could occupy our only slot. Frequency and harm outside the fixture are unknown.

Reproduction from t4 for an authorized disposable fixture only, using fresh local IDs:

```sh
L=./scratch/researcher/local
brief='Из заметок: 12 регистраций, 9 участников. Составить краткую сводку.'
"$L" task --json 'Сводка семинара' --body-stdin <<< "$brief" >/dev/null
"$L" status
"$L" task list
"$L" task show t1
"$L" task --json --key seminar-1 'Сводка семинара' --body-stdin <<< "$brief"
"$L" task --json 'Сводка семинара' --body-stdin <<< "$brief"
"$L" task show t2
"$L" report --json
"$L" ask --no-wait --json --key seminar-question 'Сколько участников было на семинаре?' >/dev/null
"$L" ask --no-wait --json --key seminar-question 'Сколько участников было на семинаре?'
"$L" ask --no-wait --json --key seminar-question 'Сколько было регистраций?'
```

Operator task key: `member_required` ([CLI](../../src/cli.rs#L688)); question replay: same m1, changed input: `message_conflict`. Two unkeyed questions in t4 gave m2 and m3. Our own member keys recover receipts within a source revision and operation ([contract](../../docs/cli.md#member-delegation)); do not assume that applies to operator tasks. CTO m3 confirmed the distinction. No duplicate found in the blank intake; OpenSpec index unavailable here.

## Objective and priority

Before: after losing a response, a coordinator can find a unique brief but cannot tie two identical briefs to distinct intentions by text. After: determine whether the intended submission was accepted and recover the right ID without creating a second copy. Unlike [L04-01](identify-reviewed-draft.md), the ordinary journey passed. COO m4: save project and ID; search before resubmitting. Reject automatic text merging: it could suppress deliberately independent work.

## Acceptance and disposition

First request a real anonymized ambiguous handoff or a requirement for automated replay. Compare two blind returns on stopped snapshots: a unique accepted brief and an independent identical brief with the test submission either accepted or absent (truth held by reviewer). Give the short lookup instruction above. Record exact ID or correctly established absence, elapsed time and new admissions. Require both correct with zero writes or launches. Stopping safely is preferable to guessing but does not demonstrate recovery.

Defer a new contract unless genuine uncertain submissions defeat the instruction or an unintended duplicate is observed. If selected, depend on a scoped identity and durable acceptance contract reviewed with CTO. On the accepted revision repeat t4: identical keyed replay after acceptance must return one original ID, replay after non-acceptance must create exactly one, changed input must conflict, a fresh key must allow a new task. Check restart and concurrent replay separately. Count admissions, not guarantees about external effects. Record any residual ambiguity before closure. No change or post-use evidence yet.
