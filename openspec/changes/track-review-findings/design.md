## Context

Schema 8 stores one feedback string and a retained candidate. QA probes and reviewer approval are distinct gates; Git publication precedes the final task transaction.

## Goals / Non-Goals

**Goals:** preserve objections across process restarts and retries, require evidence per item and offer one bounded continuation on the same candidate. **Non-goals:** automatic model upgrades, implicit consent, automatic DAG rewrites, or increased default correction budgets.

## Decisions

- Persist monotonically numbered findings and verification history with the workflow. Bind them to instruction revision, source, generation and candidate. Keep legacy feedback as one item. Keep public events small; expose text via `findings` and `report`.
- Require a fresh QA or reviewer to account for every open item from its gate. Accept explicit partial results on rework. Only a passing check closes runtime findings. Revalidate before publishing Git refs; invalidate findings on changed scope. Roll back findings together with terminal transitions.
- When engineering corrections run out, preserve the current checkout and ask the operator. With lead enabled schedule one no-tools diagnosis with the current findings and previous evidence, using the existing fenced lead path. Suggestions may clarify or split work, but only the operator can grant one more correction, restart fresh or stop. Recheck the recorded candidate before continuing. Keep analysis-only exhaustion behavior.
- Add recovery metadata transactionally through `init`. Preserve old rows without fabricating missing history. Use the existing exclusive supervisor lock for upgrades and restore from backup for downgrade.

## Risks / Trade-offs

Unstructured old responses cannot safely attest individual items. Reject incomplete approval rather than infer closure. A lost lead or changed checkout cannot grant new authority. Recommendations are advisory, not executable commands.
