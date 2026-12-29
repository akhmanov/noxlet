# Roadmap to the first public version

**Goal for v0.1:** Give a local AI team an assignment, close the terminal and return later to a verifiable result or a specific question. The operator should be able to tell who did what, which decisions were made, what failed and how much work was measured. The same CLI should serve a solo specialist and a team, in software projects and outside them.

**Where we are:** The [traced company trial](openspec/changes/adopt-independent-handoffs/evidence.md) delivered a verified candidate in 18 launches from one assignment. L05, L06 and L10 are [integrated in the development CLI](openspec/changes/show-failed-delivery-sources/evidence.md#integration-checkpoint). A new cycle still needs operator initiation or a preconfigured recurring task. See the [CLI contract](docs/cli.md) and [change index](openspec/README.md).

## Completed checkpoint: five assignments

**Checkpoint met: 5 of 5 accepted, 4 without unplanned intervention.** The [first-use check](openspec/changes/verify-first-use/evidence.md) verified offline intake. The [first-result check](openspec/changes/verify-first-model-result/evidence.md) required one manual correction. The [editorial trials](openspec/changes/evaluate-editorial-team/evidence.md) passed both independent assignments. In the [overnight trial](openspec/changes/resume-work-next-day/evidence.md), the operator recovered the rationale through the stopped CLI and answered one planned question. Only the editor ran again, in a fresh session.

| Assignment | How to judge the result |
| --- | --- |
| 1. Check first use — accepted | A new operator can initialize a project, inspect the team, queue and find a task using only the documented steps. |
| 2. Resolve a real issue from use — accepted | A specialist fixes a reproduced issue and another verifies the result against the baseline. |
| 3. Resume work the next day — accepted | Answer a pending question while stopped, restart and verify the right assignment continues once. Recover the reason for the earlier decision from the CLI. |
| 4. Produce a non-code deliverable — accepted | Give a writer and editor supplied facts and a brief. Verify the final text against the facts and constraints without Git, OpenSpec or engineering instructions. |
| 5. Compare coordination with direct assignment — accepted | Give both paths the same review brief and acceptance criteria. Compare missed issues, operator effort, time and usage. Count both executions. |

For each assignment record acceptance, unexpected operator interventions, elapsed time, launches, available usage and the first obstacle in the owning change's evidence. An explicitly requested approval is not an intervention; manually relaying a result or rescuing a stalled handoff is. Count rejected and interrupted work in the sample.

**Checkpoint:** Aim for at least four of five accepted deliverables without unplanned operator intervention. Require no lost or duplicated work and no bypassed permissions in any case. If the checkpoint fails, fix the demonstrated cause and repeat the affected scenario before expanding scope.

## Next: make the successful path repeatable

**Proposed engineering checkpoint:** [Bound autonomous cycles](openspec/changes/bound-autonomous-cycles/design.md). Give one coordinator a time-limited objective and a shared launch allowance. Require two independently selected outcomes, one safe restart and a periodic local report without a second operator submission. Rehearse expiry, uncertain execution and a pending human answer with fixtures before any separately authorized live trial. Integration and publication remain separate decisions.

Address data loss, unauthorized effects or duplicate execution immediately. For other friction, try improving instructions, skills or examples first. Open an implementation change when a problem recurs or prevents an important assignment. Include a failing example and a way to verify the improvement. Keep domain-specific processes in the project team.

**Checkpoint:** A second operator can set up their own team, choose a model, complete a task, handle a question and explain the report using the published instructions alone. Verify a clean setup on macOS and Linux and record the adapter versions actually tested.

**Rehearsed:** The [onboarding audit](openspec/changes/stabilize-operator-onboarding/evidence.md) covered an isolated Linux ARM64 install and a custom team with local workers. An independent AI tester completed the decision loop with a preconfigured fixture. The remaining check is a new human operator starting from the [source installation](README.md#install-from-source), including their own provider setup. Record the first point where they need help.

## First team trial

The [first collaboration trials](openspec/changes/enable-member-collaboration/evidence.md) verified individual handoffs and a file edit. The [five-member trial](openspec/changes/dogfood-autonomous-team-development/evidence.md) delivered a change from one assignment. To repeat the evaluation:

1. Copy the checked controller binary outside the candidate's build directory. Use a disposable source copy with the repository team, skills, tests and active change. Set a fresh `NOXLET_HOME` and point `NOXLET_TRUSTED_PROJECT` at the canonical candidate root.
2. Select local routes for the repository team, including `ux` for exploratory first-use audits and `onboarding` for clean-start reproduction. Use `config validate` and `team --json` to check the default, permissions and limits. Verify the setup with fixture workers before authorizing real calls.
3. For an authorized implementation trial, provision the isolated worker home, select the [worker route](docs/cli.md#worker-route) and use `NOXLET_PROFILE=trusted`. Same-user tools are not a sandbox. Keep only the candidate available for edits. The four leads now require trusted project tools for coordination; specialists share the candidate one at a time. For a company-led cycle use the [company operator runbook](skills/company-operator/SKILL.md) instead of the historical single-assignment steps below.
4. Submit one `task` with the outcome, allowed files and acceptance criteria. Use the frozen binary for `start`, `report --json`, `decision list --json` and `stop`. Count child runs and coordinator resumptions, including failures. Check that the supervisor stopped before removing temporary state.
5. Review the diff, reproduce the regression on the base, and run the candidate checks independently. Record member routes, usage, interventions and gaps in the owning change. Never copy credentials or raw transcripts into the checkout.

## Next backlog from the trial

The [accounting comparison](openspec/changes/observe-team-run-costs/evidence.md) and [adapter trial](openspec/changes/measure-adapter-overhead/evidence.md) give us a baseline. Use the existing reports to decide when coordination earns its extra calls.

**Deferred:** `direct`, more adapters, MCP, a TUI and built-in workflow features are outside the v0.1 plan. Revisit `direct` only if repeated real assignments show that tool-free calls dominate cost or latency and a comparison preserves quality. The [single API probe](openspec/changes/explain-worker-usage-and-failures/evidence.md) alone does not justify another adapter. Revisit other interfaces when a recurring task cannot reasonably be completed through the CLI.

## Before public release

Noxlet uses [MIT](LICENSE). [GitHub](https://github.com/akhmanov/noxlet) hosts the source and [candidate builds](CONTRIBUTING.md#github-builds). The first distribution format is a [binary archive](docs/install.md) with an adjacent SHA-256 file, plus the source build. Packaging is a rehearsal, not release acceptance.

After both checkpoints, review signing and third-party notices, and verify upgrades against the supported prior state. Include one minimal team and one collaborative example. Run `just check`, document known limits and review the exact release candidate with the operator before publication.
