# Company mission — requires a separate grant per trial

**Founder brief:** Assess our company and Noxlet independently. Challenge our assumptions. Choose the most consequential obstacle to useful autonomous work that fits the authorized scope. Plan and independently verify one improvement, explain what still required an operator and propose a measurable way to improve the next cycle. If evidence or authority is insufficient, identify the next decisive observation and wait.

Follow the [operator runbook](SKILL.md). Pin the controller outside a disposable source copy. Keep the approved company queue and select the copy with `--workspace`. Include project instructions, skills, changes, tests and fixtures. Verify the company's approved subscription routes and limits with `config validate`, `team --json` and `doctor --json`. A series ceiling applies across roots; `limits.max_runs_per_task` additionally bounds each root. Keep a single writer, with parallel read-only checks only if authorized.

## Submission sequence

Run the pinned binary from the company root. For a series use the runbook above. The individual submissions below are a separate historical rehearsal, not extra work inside a series. Supply `--workspace /absolute/candidate` on each root. Use `--json` and actual IDs. Give each lead the same factual snapshot in separate threads: trial, base, objective, observations, constraints and limits. Do not prescribe a feature, share credentials or relay peer conclusions before synthesis.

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
