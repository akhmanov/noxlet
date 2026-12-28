## Context

Schema 16 already stores the job tree, generation-fenced runs, worker events and nullable observations. The previous trial mixed a timeout with a later successful check. `report` exposed only current task rows and all-or-nothing totals. The worker also copied a delivery's body into both instruction and history, and a consultation answer into both history and the explicit result.

## Goals / Non-Goals

**Goals:** Make exceptions visible beside the root without rewriting outcomes. Attribute each attempt to its request and preserve partial measurements. Reduce repeat bytes in one prompt while retaining recovery from SQLite.

**Non-goals:** Billing estimates, counting tool calls as Noxlet runs, automatic retries, changing delegation policy or dropping history based on assumed provider memory.

## Decisions

- Read runs, job lineage, launch events and observations in the report's existing transaction. Skip generation zero approval placeholders. Distinguish attempted, launched and measured work. Preserve `t` and `x` IDs. Derive attention from historical failures and current unfinished descendants, not from free-form worker claims. A completed root remains completed.
- Add byte count and session reuse to `worker.started` at launch acknowledgement. Derive historical errors from terminal events. An absent observation or field is unknown; keep complete totals nullable and expose measured subtotals with coverage. Reuse schema 16 rather than invalidate queues for optional telemetry.
- Keep the primary instruction and explicit consultation result intact. In bounded history reference only those exact message IDs instead of repeating their text. Preserve sender, order and links. Compare a compact message path with baseline under identical fixture outputs. Compare direct assignment against delegation for a self-contained request; do not silently bypass a requested coordinator.

## Risks / Trade-offs

- A crash between spawn and acknowledgement leaves uncertain work. Missing telemetry is not proof of no launch. Follow existing reconciliation, never repeat a job to collect metrics.
- Old events may lack size or failure detail. Report unknown, never substitute a subsequent generation's error. Exclude credentials, prompt content, session IDs and private output from added fields.
- Prompt bytes do not measure cached tokens, tool traffic or model cost. Test missing sessions, repeated equal bodies and the same observable result; report measured scope and gaps.
