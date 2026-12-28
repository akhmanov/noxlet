## Context

Receipts identify committed questions. Replies already reference the question and delivery. A detached supervisor starts via a foreground child. Workers use a separate home and require an operator grant.

## Goals / Non-Goals

Get a first reply without shell configuration and preserve the ability to submit offline. No autonomous startup, credential import, schema change or full-screen interface.

## Decisions

- Wait on the existing SQLite delivery and correlated reply, using short read snapshots rather than holding a transaction or following unrelated events. Report the ID before a human wait. A timeout or disconnect never cancels or retries a delivery. Chat uses the same operation on a dedicated thread.
- Diagnose local prerequisites without probing executables or reading secrets. Setup uses existing model preferences, executable discovery and an explicit provider login in the isolated worker home. Startup still probes adapters.
- Trust belongs to the operator outside the checkout, keyed by canonical root. Pass one-time authority only to the selected supervisor. Persisting permission to start does not imply project tools. Explicit environment settings take precedence. No prompts in machine mode.
- Assign exploratory auditing and repeatable onboarding checks to independent project members. Keep domain instructions outside the runtime.

## Risks / Trade-offs

Blocking scripts must use `ask --no-wait`. A dead owner requires reconciliation rather than replay. Revocation applies to future starts; stop the active supervisor to end current authority. An offline check cannot certify provider credentials.
