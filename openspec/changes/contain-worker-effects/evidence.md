# Controlled company verification

## Development checkpoint, 2026-12-30

Working diff over b73de91. Local macOS fixtures only at this checkpoint. The earlier review reproduced delayed acknowledgement, a redirected descendant writing after stop, an identical delegated write via send or a queued sibling, and first-write overlap through a missing path prefix. Tests failed before the respective fixes. Both adapter branches now create dedicated process groups. Group cleanup is bounded and ambiguous termination requires reconciliation. Processes outside the group and remote effects remain an operator responsibility.

Followed a task from company intake through claim, workspace validation, launch, acknowledgement and report against REVIEW.md. A failed writer now holds other project launches in the same directory including the coordinator. Text-only and other directories remain eligible. The stopped operator can release the exact hold without accepting the product. A duplicate in the same root with a different key is refused; changed instructions and different destinations are not semantically compared. Cycle settlement still requires its own authority. Updated previous scenarios to inspect acknowledged writer failures before continuing, or explicitly use a review contract for read-only fixture checks.

`just check`: 161 control-loop + 23 project tests and 48 strict OpenSpec items. Verified scoped delivery reservations and replay, independent charges, inactive grants, approval destinations, 310-second synthetic trace timings, byte-preserving repeat upgrade, and a stopped watch spanning first publication with no extra events. `python3 scripts/rehearse-company.py`: 24 scripted launches, separate candidate, seven active identities, no edits in the company directory. Verified a separate Claude fixture process group after finding a second spawn branch. No live Claude inference or Linux execution here.

## L14 grant

Operator authorized one local trial of up to three hours or 60 launches, three concurrent slots, one developer at a time, previous subscription routes and 15-minute reports. The company chooses the work. Success requires two independently verified accepted outcomes without unplanned intervention, duplicates or overspend. Retain the controller, grant, verdicts and accounting. No release or integration authority.

Company baseline `b590ea22030982a4a5e93b183ee279854d164501`, disposable HEAD `fa81eef2ee1e66ddcc9a414788166c818e7c4ab5`, identical source tree `31036b779a99b7bf986d300c8b9be2b33a909623`. Pinned controller `0.3.0-dev`, schema 20, SHA-256 `0c26f677575677da1fe2d5ddfc341f915aa341e8e0969e518c2529d04ff40452`. Replaced a sandbox-incompatible `ps` fixture assertion with a group existence check. Offline `just check` inside the inspection policy passed 184 Rust tests and all 48 OpenSpec items. Verified only the writer policy could write the candidate source directory. Private control data and the company source directory were inaccessible to trial worker probes.

Started `c1` from the usual project and home with an empty queue, `--workspace` pointing to the disposable checkout, 30 per root and depth two. Verified the first active CEO assignment and budget through plain `status` in the company project. OpenCode 2.5.1; `niner/cx/gpt-6.3-astra#high` for leads, architect, UX and reviewer, `niner/cx/gpt-6.2-sol` for developer-1, tester, onboarding, research and release. Developer-2 excluded by the external launcher. Trial-only account copy and private ledger outside both checkouts.

## L14 final disposition — independent receipt review

The pinned controller's stopped `status`, `cycle show c1`, `cycle report c1`, `task list` and `decision list` agree for company `fe49c965c38ef7c04b69a91fc751aba4eb30be9ad640829ad95736235393f1ea`. The final snapshot was recorded 4,490 seconds after creation (1 h 14 min 50 s). Four periodic snapshots showed 10, 21, 29 and 40 charges. Final: 47/60 charged, acknowledged and measured, zero reserved or outside the series. All 21 tasks and nine deliveries completed, no workers, unresolved ownership, holds or pending decisions. The four developer assignments each ran once; t18 was a distinct correction. No operator rescue or duplicate writer launch was observed.

Cross-checked the parent links, roles, explicit verdicts and cumulative product SHA-256 in each CTO, tester, reviewer and CPO result against the corresponding current CEO acceptance:

| Outcome | CEO | CTO | Tester / reviewer | CPO | Product diff SHA-256 |
| --- | --- | --- | --- | --- | --- |
| Pinned assignment timeout before restart | t1 / r2 | t5 | t7 / t8 | t9 | `093b22dfbe1da15cd17ece5fba169924cd0056a73df2b56783a6a33d05908636` |
| Workspace inspection versus cycle settlement | t11 / r4 | t14 | t19 / t20 | t21 | `56c80eb2204616a0c3d4a4385c08db4a9488a1359ab174714b503e20ad0b290e` |
| Historical failure generations versus current advice | t23 / r6 | t26 | t28 / t29 | t30 | `ae748eb5c640f196b056b9dfd420a7880fd7aad7029349cb3f1acd198e028236` |

The first review of outcome two blocked despite a passing test (t17 vs t16); t18 corrected the guide before both rechecks. For outcome three t28 could not reconstruct the preceding hash; t29 and t26 reported matching it independently. The final controller freeze matches r6. CTO reported 188 tests and 51 strict validations. The CEO finished because 13 calls could not cover the planned 24-call verification and correction allowance. The three local acceptances exceed the target of two. This review checked receipts, not a new build or an audit of every filesystem effect. History cases used synthetic repeats; unaided use and reduced incidents remain unproven. No integration, release or publication decision.

## Independent source review and local integration

After operator approval, verified all three stored patch hashes and compared the disposable tree and live cumulative diff with the r6 freeze. Applied only the cumulative diff to `d9eba4c`; the product SHA-256 matched r6 byte for byte before release preparation. Retained the three initiative records and owning changes. The trial account directory was removed and the company route settings matched the saved original.

Reviewed `task show` against the pinned assignment and effective claim limit; traced `status` and watch through the same held job data and stopped inspection/settlement paths. Compared recorded `sequence` and `generation` with the live cycle snapshot and exclusive replay cursor. No new authorization or persistence path. `just --command cargo test --offline --locked --test control_loop -- recovery:: --test-threads=4` passed 31/31. A pre-existing CLI reference sentence about coordinator returns needs qualification for workspace holds in the release preparation.

## 0.3.0 local candidate

Integrated the L14 freeze as `9d3eb9a`, clarified the reservation and workspace hold distinction and updated upgrade instructions in `1faea71`. Candidate `1261e0ff41e146e50b65268243d1b611bd0f8158` (tree `a6683646f79c7a205a299d14a41ba3185ab73650`) also handles [interrupted frame reads](../read-fragmented-member-requests/evidence.md#030-candidate). `just check` on Apple Silicon: formatting, Clippy, 165 control-loop tests, 23 project tests and 51 strict OpenSpec validations passed. `python3 scripts/rehearse-company.py` completed all 24 fixture launches.

Compared the packaged CLI with the pinned controller against the stopped L14 company: byte-identical JSON for status, task list, cycle show/report, decision list and report; five stored snapshot markers and 900 s for t27 in human output. Database SHA-256 unchanged. A 28-column PTY, a pipe and JSON distinguished the 300, 120 and 900 s assignments without writes. A separate packaged fixture on `1faea71` checked the historical pointer on c2 rather than c1, recorded generation 1 and completed four funded launches with a single draft write. See [distribution checks](../distribute-prebuilt-releases/evidence.md#030-local-candidate).

No blocking L14 review finding remains for local integration. Both Alpine targets passed 188 tests and package checks on the final candidate tree. Native hosted release verification, operator acceptance of the exact commit and publication are separate steps. The trial does not establish safety for escaped descendants or external effects.
