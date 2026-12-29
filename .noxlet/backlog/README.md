# Initiative intake

Any member may report a signal, including one from another user or a GitHub issue. Search existing records and the [change index](../../openspec/README.md) before creating `<short-outcome>.md`. The accountable lead maintains one record per outcome. A tool-free owner returns the entry for an authorized writer to persist verbatim; record this assistance. Link evidence instead of copying transcripts, task lists or specifications.

```markdown
# Outcome
Owner: cpo | cto | coo (choose one)
State: observed | investigating | ready | delivering | evaluating | closed | deferred
Origin and evidence: source, affected user, expected vs actual, uncertainty
Objective and priority: why now, competing work, dependencies
Acceptance: observable result, baseline and verification method
Disposition: rationale, next condition, links to changes, trial IDs and evaluation
```

CPO triages user needs, CTO engineering risks, COO process problems. Merge duplicates, reject with reasons, investigate weak signals or improve a procedure. Mark ready only with scope, dependencies and a measurable outcome. Propose a separate OpenSpec change for development; link related changes as needed. Reassess after use, including partial or adverse results.

**Worked example, not queued:** [Two reviewers missed a public field name](../../openspec/changes/verify-first-model-result/evidence.md#team-assignment). CTO triages a suggestion to rename the JSON field. The failure was checking a summary instead of the actual public response. Defer the rename; investigate whether checking the exact response catches the mismatch on a comparable walkthrough. Revisit only if the underlying contract still causes errors.
