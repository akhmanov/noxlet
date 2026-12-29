# First live mission — pending separate authorization

**Founder brief:** Assess our company and Noxlet independently. Challenge our assumptions. Choose the most consequential obstacle to useful autonomous work that fits the authorized scope. Plan and independently verify one improvement, explain what still required an operator and propose a measurable way to improve the next cycle. If evidence or authority is insufficient, identify the next decisive observation and wait.

Follow the [operator runbook](SKILL.md). Use a frozen binary outside a disposable source copy and a fresh `NOXLET_HOME`. Include the actual project instructions, company files, skill catalogs, active changes, tests and a local fixture for nested probes. Make local [route assignments](../../docs/cli.md#portable-configuration-and-skills) for authorized subscription models and check `config validate`, `team --json` and `doctor --json` against the grant. No remote effects or production queues. In the copy, set a single slot and an agreed `limits.max_runs_per_task`; the controller enforces this per root, not across the trial. Budget the whole sequence before launch or split it into smaller authorized phases.

## Submission sequence

Run the pinned binary from the candidate root. Use `--json` and actual returned IDs, replacing the placeholders below. The operator provides the **same factual snapshot** to each lead in separate threads: trial and base ID, mission, current objective, unresolved observations from previous evidence, relevant product and architecture constraints, available work and limits. Include the brief above. Pass the snapshot in a UTF-8 body file, up to 32 KiB. No peer conclusions, feature choice, solution or access secrets. Leads require explicit project tool trust and have project-wide visibility. For independent assessments, instruct them to use only the shared snapshot before synthesis.

```text
task --skill company-bootstrap "<trial>:strategy Assess independently." --body-file <snapshot>
task --to cpo --skill product-discovery "<trial>:product Assess independently." --body-file <snapshot>
task --to cto --skill engineering-management "<trial>:technical Assess independently." --body-file <snapshot>
task --to coo --skill operational-review "<trial>:operations Assess independently." --body-file <snapshot>
task --to ceo --after <four-comma-separated-IDs> --skill strategic-planning "<trial>:synthesis Compare assessments and request relevant advice. <limits>"
```

Use `start` only after checking the whole queue. Follow `report`, `task show`, `thread show` and `decision list`. A successful prerequisite passes its result; inspect the content for blockers before continuing. On missing advice, obtain the correlated answer or hold the decision. Include the relevant evidence again when assigning a new root.

1. Have the chosen owner return a Markdown initiative with priority, alternative, user scenario, baseline and acceptance. Record any verbatim persistence by the operator. Assign a permitted writer to prepare a **separate** OpenSpec change from the team's decision. Review scope before edits; if outside the grant, return a pending request.
2. Assign CTO the change, authorized workspace, restrictions and remaining budget. Use `developer-1` for the scoped patch. Freeze the candidate revision or base plus diff identity. Assign `tester` and `reviewer` independently on that exact candidate. Keep one slot. Return blockers for correction and repeat affected checks. Ask CTO for technical disposition and CPO for original-scenario evaluation. Stop at a reviewable candidate.
3. Supply COO a sanitized report and ledger. Compare one process change on equivalent work using identical quality criteria, time, launches, failures, rework and interventions. If there is no comparison yet, mark it pending. Ask CEO for an `executive-brief` with evidence, dissent, dependencies and next action.
4. Stop supervision. Verify baseline failure or unmet outcome, candidate success, diff scope and `just check` independently. Separate scripted, assisted, autonomous and unverified outcomes. A completed assignment is not acceptance. Review the [strategic targets](../../.noxlet/company/OBJECTIVES.md) against evidence; a single trial cannot establish sustained autonomy.
