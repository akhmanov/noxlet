## Context

CEO r2 selects CPO t11's reverse lookup after engineering and capacity advice. `decisions::records` already separates task and delivery IDs and supplies `decision show`. The operator table drops that distinction. Its renderer also serves embedded task decisions.

## Goals / Non-Goals

**Goal:** Pick the right `task show` command from a remembered choice without a manual join.

**Non-goals:** Resolve applicability to a revision, prove execution, answer an approval, add search or change member visibility.

## Decisions

- Use the existing per-row nullable `task` in a distinct metadata position, such as a Task column before Choice with a dash for absence. A string inside the title or reason is ambiguous. Never follow replacement links to fill gaps: the successor can have a different source.
- Select this presentation at the unfiltered operator list boundary and require verbose text. Share existing author, choice, reason and replacement formatting. Verbosity alone would also affect embedded and filtered views.
- Keep the single read and existing authority checks. No persistence, migration or new crash window: an interrupted read can be repeated. Compare to record detail on disagreement; stop rather than infer.

## Risks / Trade-offs

- Additional width can wrap text. Check narrow output with misleading prose and confirm the metadata stays attached to its row.
- The link outlives changes in task state. Direct readers to `task show`; compare waiting and rejected states separately.
- JSON already solves lookup for scripts. Prefer the one-read human view for historical choices with unknown IDs. Fall back to JSON or individual detail if attribution, first-cycle behavior or verification capacity fails. Time savings in unaided use remain unknown.
