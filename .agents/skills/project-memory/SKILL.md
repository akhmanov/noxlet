---
name: project-memory
description: Curate a verified Noxlet project decision into existing documentation, preserving its rationale and scope.
---

Use the supplied decision or inspect `noxlet decision list --json`. Follow
supersession links to the current choice. Distinguish an operator answer from
a team's recorded recommendation. Neither expands permissions.

Choose one home for the knowledge: `PRODUCT.md` for intent, `ARCHITECTURE.md`
for invariants, `docs/cli.md` for verified behavior. Write one short paragraph
with the decision, the reason and the observable consequence. Avoid local IDs,
private transcripts, credentials and speculation. If no edits are authorized,
return the proposed paragraph for the maintainer to apply.
