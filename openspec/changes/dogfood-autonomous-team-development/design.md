## Context

At `67d1735` the terminal shows the author and body of each post, then pending deliveries. After successful replies the operator loses the visible connection between a question, its recipients and the answers. The JSON snapshot already contains these links.

## Goals / Non-Goals

**Goals:** Observe a whole development cycle initiated by one operator task. Preserve an independently testable change to the terminal view. Measure how much coordination the operator actually had to do.

**Non-goals:** A general workflow engine, an automatic merge, publishing, changes to who receives messages, or a new format for machine consumers.

## Decisions

1. Use the existing default recipient and terminal delegation protocol. `nox` receives child outcomes and records a decision. A single slot makes waits and handoffs observable. Independent assignments remain possible. Keep the sequence in project instructions rather than adding a planner to the runtime.
2. Select Astra high and Sol through local profiles for the trial. Use a tool-denied coordinator and explicitly trusted project members for analysis, editing and verification. Only the developer is asked to write source. These are instructions to same-user processes, not filesystem isolation.
3. Use a frozen controller, an isolated home and a disposable copy of the source. Keep credentials, raw worker output and local routes out of source control. Review the allowlisted diff before applying it to the checkout. The coordinator cannot certify its own output.
4. Derive the display from the existing thread snapshot. Use the original deliveries, not current subscriptions. Preserve message order, text and failure visibility. No extra storage or model calls on read.

## Risks / Trade-offs

- An interrupted worker might have edited the candidate → stop and inspect before retry. Confirm a lost process has stopped before reconciliation. Never automatically repeat a failed trial.
- Context and cost can grow with repeated handoffs → bound the request to 13 calls and one slot, preserve usage by member, and distinguish runs from provider requests. Leave room for a correction and recheck.
- A project-specific team may not generalize → keep the starter team independent. Use an offline fixture for the project configuration and require explicit authorization for live trials.
