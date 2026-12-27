---
name: noxlet-review
description: Use when reviewing Noxlet changes to decisions, worker ownership, recovery, subscriptions, CLI output or adapter execution.
---

# Review the boundary that can fail

Read `REVIEW.md` and the selected OpenSpec delta. Work read-only unless explicitly asked to fix. Follow one real command through persistence and external effects. For each changed guarantee, pick a counterexample:

| Boundary | Pressure case | Required evidence |
| --- | --- | --- |
| Answer | Two terminals answer while the supervisor is down; input changes before dispatch | One conditional commit and one `decision.resolved`. Loser: exit 1, stderr `decision_conflict` in JSON error form. Original answer remains history; changed scope requires a fresh decision before execution. |
| Replay | Disconnect between commit and delivery, resume after the last processed sequence | Project-local exclusive `--after`; one NDJSON object per matching event, no terminal decoration. A cursor belongs to the consumer. Offline stream stays live for local writes. |
| Ownership | Crash just after spawn, then expire the lease | No second writer on expiry alone. Fence stale reports by attempt and generation; verify termination or quarantine before reuse. |
| Success | Adapter prints success, then fails or never exits | Provisional output cannot complete work. Check process exit, attempt identity and required evidence. |
| Policy | Approve revision A, then try revision B or a denied action | Re-check the actual target and effective policy at execution. Approval cannot override deny. |

Do not treat an in-memory test, a timestamp cursor, a prompt instruction or a green subprocess exit alone as evidence for another boundary. Distinguish an observed defect from an untested scenario. Report each blocker with location, trigger, consequence and smallest verification. If the surface is not implemented, describe the gap rather than inventing a code finding.
