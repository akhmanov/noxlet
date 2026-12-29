# L04-03 — Retrieve the original queued answer after a stopped start

Owner: cpo

State: deferred

Priority: 3 — instruction first; decision r1, t1/th1. [Operator replay](../../openspec/changes/unify-member-interactions/evidence.md#independent-checks-and-priorities) recovered the original answer without resubmission.

## Origin and evidence

Onboarding **t3** followed the [stopped-question receipt](../../docs/cli.md#conversations) on schema 17 with a preconfigured local fixture and no interactive input. A first-time operator received m1/th1 and a `Start` instruction, but `start` failed with `untrusted_project`. `doctor` had reported missing trust. `wait` returned exit 0 with `state: queued`, `blocked: false` and no reply. One delivery x1, generation zero, no attempts. `stop` found no running supervisor. Answer retrieval, restart and interactive consent were not tested. No evidence of a lost answer.

Key replay steps from t3 on an authorized clean disposable fixture only (IDs local to this example):

```sh
L=./scratch/onboarding/local
"$L" init
"$L" doctor
"$L" team
"$L" status
"$L" start </dev/null
"$L" ask 'What is 1 + 1?'
"$L" start </dev/null
"$L" thread show th1 --json
"$L" wait m1 --json
"$L" start --json </dev/null
"$L" report --json
```

## Objective and priority

Before: a coordinator with a queued question cannot follow the receipt alone to an answer in a fresh noninteractive project. After: the coordinator recognizes the missing trust decision, keeps the question ID and retrieves the correlated answer once authorized. The [README](../../README.md#ask-your-first-question) already states the prerequisite. The observed gate is expected, and the trial could not grant trust. A confusing receipt is plausible; user error and delivery failure are unproven. This ranks below [uncertain admission](recover-uncertain-submission.md). No matching intake; OpenSpec index absent.

## Acceptance and disposition

Try one instruction beside the receipt in a future comparison: “Noninteractive start requires prior project trust. Check readiness with doctor, retain m1 and wait on that ID after authorized start. Do not ask again.” Reject bypassing trust. Compare unaided and instructed operators: both should identify the missing decision and avoid resubmission; count errors and interventions. Reopen if the instruction fails or a pretrusted run loses the reply.

Dependency: a separately authorized, already trusted stopped fixture. Repeat the original single `ask` there, then `"$L" start`, `"$L" wait m1 --json`, `"$L" thread show th1 --json`, `"$L" report --json`. After completion run `"$L" stop`, reread, restart and reread once more, then stop. Require `state: done`, `reply.reply_to: m1`, the same fixture answer, one delivery and one total attempt across reads. Retain the denial case on an untrusted fixture. Record revision and remaining gaps after real use; no accepted revision or successful reply observed here.
