# Offline verification — 2026-12-29

Candidate: `change/continue-inspected-work` working diff over `42921da5ebc3fcd0dadc8e1148d8ddd54abc889b`. Reviewed against `REVIEW.md` and the inspected-work delta.

## L13 provenance

The earlier trial used a pinned controller and a separate queue. It stopped after 28 of 60 launches in 3,341 seconds, with a peak of three workers. The developer timed out on t15. The operator checked the effects, reconciled the coordinator and allowed verification without replaying the writer. `shasum -a 256 target/l13-42921da/*.patch` matched both frozen patches:

- `93e414e7df502ca048f3c67fb799cfcca824bddac32315fb7938cc50c576a41c`: replacement acceptance detail, accepted in r2. Tests distinguish a proposed substitute, a successful but unaccepted one and the latest acceptance on a shared substitute.
- `74f234932c9a6a601bfe0121bcc6ad72929b46a296981ddebe2e06a305cf8224`: cumulative patch, applied once. Tester and reviewer blocked the queue display and r4 withheld acceptance. Reproduced the lost path space in a narrow PTY. The local correction escapes spaces in stacked paths; the real 16-column PTY, pipe, control-character and empty-state checks pass. This correction has no new live verdict.

## Boundaries exercised

- A six-launch fixture series used one company queue across two roots, delegation, restricted work, a consultation and a recorded decision. The selected copy had invalid company configuration. All five trusted launches wrote there; none wrote at the company root. Replayed intake preserved its receipt; changing the workspace conflicted. Addressed notes followed the task while ordinary thread messages did not. Persistent sessions resumed only on returning to the same assignment scope. A member redirect, directory substitution and symlinked state overlap were refused. The last case and skill paths resolving against the copy were reproduced and fixed during review.
- Verified the 13-member roster: 900 seconds for both developers, 300 for the other eleven. Fixtures rejected 0 and 3601, enforced a shorter startup cap and prevented extension after intake. The acknowledged limit is in the attempt report. An interrupted worker with open descendant pipes still requires reconciliation.
- A stopped inspection recorded the revision and operator rationale without changing the failed generation or its charge. An injected event failure rolled the decision back. Active, stale, uncertain, duplicate, text-only, review and non-timeout cases were refused. A reserved successor consumed exactly the fourth launch on restart; the draft contained one write. Task, cycle and report views retained the decision.
- A v0.2.0 binary silently omitted a workspace from a schema 19 assignment before the version fence. On a disposable copy of stopped L13, the new reader refused 19, `init --upgrade` preserved history, and v0.2.0 refused 20. The inspected t15 disposition on the copy produced r5 and `finished` with 28 attempts, 28 charged and zero reserved. t15 stayed failed and r4 remained intact. Restoring the backup let the previous executable read `held` again. The original database hash was unchanged. Tests also rejected unresolved ownership, a missing column and a missing view without changing database bytes.

## Checks and limits

- `just --command cargo build --offline --locked` succeeded. `python3 scripts/rehearse-company.py` completed 24 local fixture launches with the expected denied route, blocked v1, checked v2 and stopped writer.
- `just check`: formatting, Clippy with warnings denied, 152 control-loop and 23 project tests passed; strict OpenSpec validation passed all 47 items. `git diff --check` was clean.
- macOS fixtures only. No new provider calls, live acceptance, integration into main or release. Working directory selection is not a sandbox or a content freeze; keep trusted directories stable through launch. Stop old clients before upgrading. An inspection is an operator attestation, not automatic verification of external effects. Existing independent queues remain separate.
