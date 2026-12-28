## Context

Two independent outcomes share one method: short synthetic briefs, no tools, deterministic acceptance criteria and an operator reviewing final outputs. Keep the assessment in this repository; give workers only editorial inputs and the normal Noxlet response protocol.

## Goals / Non-Goals

**Goals:** Verify a draft reaches an editor without manual relay. Compare two paths to an accepted fact-check, accounting for both runs and missed issues.

**Non-goals:** A benchmark of model quality, a new product workflow, real publication, or any resume operation on assignment 3.

## Decisions

- Pin the same controller for three disposable projects. Use a fresh home and database per project, one slot, fresh sessions, no project tools, and OpenCode Sol without an effort override. Keep the credential setup private. Use no Git checkout, product sources, engineering instructions or OpenSpec in the editorial projects.
- Assignment 4: place facts in a shared thread. Queue a draft, then a revision with `--after`. Only the writer sees the request to invent a short heading. The editor must keep it; compare the two headings to check transfer. Accept exactly two nonempty lines: a three-to-five-word heading and a body of 35–55 whitespace-separated words including all facts. No unsupported details.
- Assignment 5: use the same brief, model, scoring key and final output format in both projects. One submission goes to the fact-checker, the other to a coordinator instructed to delegate once to an identically configured checker and reconcile its result. Require the child to run. Score each final answer against the predeclared key; compare misses, false positives, corrections, operator actions, elapsed time, step counts, cache and input separately.

## Risks / Trade-offs

Cap launches at two for writing, one for direct review and three for coordinated review. Rehearse locally. No automatic retries or substitutions. Stop and record uncertain or failed outcomes. A single pair cannot establish a general cost or quality ranking. Report the duplicate operator setup cost outside the model counts.

## Acceptance key fixed before execution

All material below is fictional. For assignment 4 require: book swap, 17 May, 14:00–16:00, Willow Library, Room B, free entry, no registration, at most three books per visitor, unused books returned to their owners. No promises about refreshments or parking. The published sample is in English.

For assignment 5 the source is a repair workshop on 8 June, doors at 09:30, work from 10:00 to 12:00, Studio 4, free admission, 18 places, registration by 5 June, one small electrical item per booking, spare parts charged separately, no guarantee of repair. Parking is unspecified. The supplied copy has twelve numbered claims. Report exactly the following discrepancies and the corresponding corrections, in order:

| ID | Problem | Correction |
| --- | --- | --- |
| 02 | Starts at 09:30 | Work starts at 10:00; 09:30 is doors only. |
| 05 | 20 places | 18 places. |
| 06 | Registration by 6 June | Register by 5 June. |
| 07 | One item per person | One small electrical item per booking. |
| 09 | Parts included | Parts charged separately. |
| 11 | Free parking | Unsupported; remove, do not claim the opposite. |

IDs 01 (date), 03 (end), 04 (room), 08 (admission), 10 (no guarantee) and 12 (doors) are correct. Acceptance requires six correct findings, no false positives, no invented replacement facts and no manual correction.
