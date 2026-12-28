# Portable team · 2026-12-28

Working diff on `change/enable-member-collaboration`, based on `bce1203` with the preceding direct-assignment changes in the working tree. macOS, OpenCode 2.5.1.

## Local checks

- `just --command cargo test --locked portable::` first reproduced missing profile inheritance, absent skill diagnostics and unsupported member definitions. The five passing scenarios cover per-field provenance, environment and local overrides, refusal of local grants, a native Markdown definition, project/user priority, duplicate and missing skills, escaping symlinks, explicitly activated instructions, lazy metadata and relative resources.
- `NOXLET_HOME=target/inspect-team target/debug/noxlet config validate --json` reported three members. `config show --effective --json` resolved `openspec-explore`, `openspec-apply-change`, `ponytail` and `noxlet-review` from the existing repository. The test for absence of a project now checks outside the checkout because the repository has a real root marker.
- `just check` passed formatting, Clippy, 54 control-loop and 11 project tests and 13 strict OpenSpec validations. The existing schema 14 accepts assignments without skill metadata.

## Authorized trial

A frozen candidate used a disposable copy of the repository team, existing skills, a user profile, a local reviewer override and isolated worker home. The external coordinator supplied one shutdown scenario to `reviewer` with `--skill noxlet-review`. OpenCode selected `niner/cx/gpt-6.3-astra#high`. One tool-denied call completed, 11,804 observed input and 109 output tokens. No retries or interventions. Supervisor stopped; temporary state removed.

The reviewer recommended verifying shutdown from a fresh client after a bad skill edit. `malformed_skill_cannot_disable_shutdown_or_hide_a_running_worker` reproduced `invalid_config` on stop. State-only commands now avoid parsing mutable team configuration. Verified visibility of the original PID, supervisor shutdown and interrupted task state with an isolated hanging fixture.

## Scope and gaps

No live project tools, native skill execution, credential inheritance, mixed adapters or Linux trial. Project-tool fixtures verify catalog delivery and access to relative resources. Whether a model follows lazy-load guidance is not enforced by Noxlet. Subsequent communication, delegation, decision and mixed-team tasks remain open.

## Attempt authority and bounded child assignments · 2026-12-28

Same working branch and base, macOS. Schema 15 adds task lineage, parent generation, bounded call reservations and one correlated wait per parent. Prior databases are refused, not reset. No schema migration was attempted.

- `just --command cargo test --locked collaboration::` initially showed `invalid_config` for permissions and successful operator intake with a forged caller context. All 11 collaboration scenarios now pass. Reviewed CLI routing before project discovery, private capability lifetime, generation and ownership checks, admission under the write lock, successful process exit before terminal delegation and wakeup on the matching child only.
- Reproduced duplicate intake on repeated CLI submission (`t3` instead of `t2`), a retry past the run ceiling, serial scheduling despite two slots and dispatch after delegation was revoked during an offline answer. Corrected each and verified the original counterexamples. A permission added after intake cannot expand the original assignment. A bad worker exit cannot commit a terminal delegation.
- One-slot fixture: the parent yielded, the child requested operator input, supervision stopped, an offline answer was saved, and the child then parent resumed exactly once. Additional cases cover ancestor cycles, insufficient capacity for a continuation, depth, rejected operator commands, a forged live capability, changed revision and stale calls after exit. Independent members filled two slots while a second assignment to one busy member stayed queued.
- `just check` passed formatting, Clippy, 65 control-loop tests, 11 project tests and 13 strict OpenSpec validations. `git diff --check` passed. `NOXLET_HOME=target/inspect-team target/debug/noxlet team show architect` showed the configured developer and reviewer recipients.

### Authorized one-slot trial

A frozen development binary ran an isolated, tool-denied project with one slot, maximum depth one and three calls. The architect (`niner/cx/gpt-6.3-astra#high`) delegated regression test design to the developer (`niner/cx/gpt-6.2-sol`), then resumed with its result. Both tasks finished without manual intervention or retry. Two architect calls reported 14,077 input / 134 output tokens; one developer call reported 12,167 / 383. The supervisor stopped and the disposable home was removed.

The suggested test assumed a new grant could expand queued work. The implemented rule is stricter: both pinned and current grants must allow the recipient. Fixtures verify both directions, including a queued child following restart. The live trial preceded final retry, deduplication and revocation fixes. It used the terminal delegation protocol, not the trusted shell CLI channel. The latter was exercised with subprocess fixtures. No thread-based messaging, live file edits or second adapter were tested.

## Conversations, decisions and mixed execution · 2026-12-28

Same base and working branch, macOS. Schema 16 replaces the old process-specific queues with jobs, tasks, deliveries, discussions and decision records. Existing incompatible state is refused. The checks below cover the current scope; the earlier sections are checkpoints.

### Authorized team trial

An external coordinator used a frozen binary, an isolated project and worker home, one slot and at most three calls per assignment. Only OpenCode's `niner` route was provisioned. Neither task required a retry. The supervisor stopped and the temporary state was removed.

| Member | Model | Calls | Reported input / output tokens |
| --- | --- | ---: | ---: |
| architect | `niner/cx/gpt-6.3-astra#high` | 2 | 14,671 / 169 |
| developer | `niner/cx/gpt-6.2-sol` | 2 | 14,733 / 438 |
| reviewer | `niner/cx/gpt-6.2-sol` | 1 | 12,336 / 502 |

- Independent: the architect consulted the reviewer, resumed and used `project-memory` to record `r1`, retaining operator-only subscription wakeups and caller-only replies. The coordinator checked the rule against actual deliveries and curated it into [Conversation delivery](../../../ARCHITECTURE.md#conversation-delivery). The reason is to prevent duplicate work and cascades. No operator answer was needed.
- Ask first: the developer asked which duplicate-delivery case to cover. The trial operator specified restart, log inspection and reply count. The resulting `replayed_send_and_duplicate_subscriptions_have_one_effect_after_restart` fixture verifies the case, including a conflicting reuse of the key. This was the only operator answer. The separate runtime approval gate was exercised with fixtures.

### Authorized implementation trial

One `developer` run on `niner/cx/gpt-6.2-sol` through OpenCode 2.5.1, one slot, one call, trusted project tools. The frozen controller and disposable candidate were separate. The candidate contained example tests and a blank file. Sol wrote a test that injects a SQLite abort at `message.sent` and retries the same keyed group submission. No retry or intervention during execution; 26,824 input / 952 output tokens, 25,796 ms. Counts include supplied context; repeated context was not metered separately. Supervisor stopped; temporary files removed.

The coordinator reviewed the output, strengthened the failure check to `database_error`, checked participant rollback and integrated the test. `just --command cargo test --locked group_send_rolls_back` passed. The CLI uses another connection, so the trigger was installed in the disposable database, not as a connection-local TEMP trigger. A retry produced one message and two deliveries. The model did not run the checks or edit the checkout.

### Adapter qualification

- Installed OpenCode 2.5.1 and Claude Code 2.1.345 passed a mixed startup and shutdown probe. A separate local streaming API fixture served two requests from the installed Claude Code CLI (`opus`, high effort) in the same discussion alongside an OpenCode fixture task. Both deliveries completed at generation 1, reporting 14 input / 18 output tokens in total from the synthetic responses. This checks CLI invocation and result parsing, not model quality or billable usage.
- Mixed fixtures check separate credentials, JSON error handling, unsupported effort and route changes. Switching a member from OpenCode to Claude Code kept the discussion without forwarding the old session. No live Anthropic inference or Linux trial. CLI tools run with the user's privileges; the isolated project is not an OS sandbox.

### Boundary review

Traced `send` through `conversation::send`, transactional posts and jobs, `jobs::claim`, supervisor launch, successful adapter exit, `jobs::finish`, reply and filtered log. Verified that a lost owner quarantines a delivery, an unrelated post cannot release a waiter, and stopped reconciliation releases only the matching caller. Lost native sessions can be retried using history. A changed approved instruction requires a new approval even after a worker question. Records, comments and messages do not answer gates.

Reproduced and fixed a queued consultation running after an ancestor lost delegation rights, merging identical decisions across distinct deliveries, an unsubscribe adding a participant, and filtered logs omitting group recipients, task notes or discussion events. Targeted CLI tests failed before each fix. Member record deduplication now uses the originating job and generation; `decision list --task` cannot mistake a delivery for a task. Supersession preserves the source. Event receipts exclude message bodies and rationale.

### Final checks

- `just check`: formatting and Clippy passed, 76 control-loop tests and 11 project tests passed, 13 strict OpenSpec validations passed. `git diff --check` passed.
- Checked `target/debug/noxlet --help`, `task --help`, repository `config validate --json` (three members) and `team show architect` (both skill sources and both permission lists). A fresh isolated project reported both installed adapter versions through `status --json` and stopped cleanly with an empty queue. Offline, a group send queued `x1` and `x2`; `task --thread th1 --require-approval` returned `t3`. Recording `r1` left `d1` pending, and `log --task t3` showed the three applicable events without the decision text.
- No blocking finding remains in the reviewed scenarios. Live trials preceded the final fixes to event filtering and record identity; those fixes were verified with local subprocesses and SQLite.
