# Direct team assignment · 2026-12-28

Working diff on `change/route-tasks-to-team-members` based on `bce1203`, macOS. Schema 14 rejects schema 13 without rewriting it. Stop prior supervisors with the original client and use a separate state home.

## Verification

- `just --command cargo test --locked direct_team_assignment_is_pinned_without_a_leader` first failed at `init` with `invalid_config`. The final test covers sole, explicit, default and ambiguous routing, Markdown overrides, an edited profile, restart and zero lead rounds.
- `just check` passed formatting, Clippy with warnings denied, 49 control-loop tests, 11 project tests and 13 strict OpenSpec validations. `git diff --check` passed. Checked `target/debug/noxlet task --help` against the CLI reference.
- Reviewed intake through the committed assignment and event, operator overrides at claim, launch intent, actual selector, session scope, cooldown and reporting. Removed standalone triage tests with the protocol; moved lead loss, throttle and guidance checks to explicit goals. Fixtures cover denied tools, removal of a named member, missing adapter variant support, stale answers, partial output, stopped recovery and no replay after restart.

## Authorized self-development trial

An external coordinator used a frozen copy of the development binary and OpenCode 2.5.1 in a disposable project with an isolated worker home. Two direct assignments using supplied text only, tools denied, one process at a time. Both completed without retries, human intervention or a coordinator call. Supervisor stopped and temporary state removed.

| Member | Selector | Calls | Observed input / output tokens | Result |
| --- | --- | --- | --- | --- |
| developer | `niner/cx/gpt-6.2-sol` | 1 | 12,162 / 70 | Suggested verifying that changing the default after enqueue preserves the original recipient. Covered by the direct assignment test. |
| architect | `niner/cx/gpt-6.3-astra#high` | 1 | 11,403 / 71 | Suggested testing provider backoff after editing a queued member's route. |

The second case exposed an actual defect: `just --command cargo test --locked pinned_route_cooldown` initially reported `test/fixture` instead of `test/special`. The fix keys cooldowns to the attempted model across variants and preserves admission blocking after restart. The regression and full suite passed after the fix.

## Limits

The live calls preceded the cooldown fix; throttle, interruption and recovery were verified with fixtures. The model catalog advertised `high` and `xhigh` for both selected routes. Sol used the default, not an assumed `medium`. OpenCode resolves individual variant names; Noxlet checks adapter support and passes the exact selector. Usage is adapter-reported, not a billing statement. No live project edits, cross-member delegation, second adapter or Linux qualification.
