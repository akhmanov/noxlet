# Review policy

Compare the candidate to its actual base and the owning change. Trace one representative request through the CLI, persistence, execution and reporting. Review the diff, not just the author's summary.

1. **Intent:** Does this deliver the accepted scenario? Are planned features still labeled as planned? Is each external record owned by one source?
2. **Failure:** What survives a crash between intent and effect? Can a stale worker, duplicate answer, retry or cursor silently lose work or repeat a write?
3. **Authority:** Who can perform the effect at execution time? Check working directory, child privileges, credentials, operator-only actions and the actual target revision.
4. **Operations:** Are terminal output and machine streams distinguishable? Are subprocesses bounded, diagnostics useful and logs free of sensitive data?
5. **Maintenance:** Is each new crate, abstraction or configuration key justified by current behavior? Can the change be smaller without losing guarantees?

Report findings in severity order with file:line, trigger, consequence and verification. Separate confirmed defects from open product choices and evidence gaps. If nothing blocks the change, say so and list what was exercised. A review request alone does not grant permission to edit, merge or publish.
