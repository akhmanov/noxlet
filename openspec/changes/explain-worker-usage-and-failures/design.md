## Context

Schema 16 has generation-scoped observations and append-only events. OpenCode emits `step_finish` counters and `tool_use` events. Claude Code print mode returns an aggregate usage object, not the same stream. The previous explicit skill failure has no retained payload to diagnose retrospectively.

## Goals / Non-Goals

**Goals:** Make missing counters explicit, reconcile the same attempts by route and request, and distinguish failure classes without logging payloads. Validate direct feasibility with the same model and result check.

**Non-goals:** A billing formula, automatic response repair, an implicit fallback, a new credential store or a production direct adapter.

## Decisions

- Commit numeric counters in a `worker.measured` event with the existing observation in one transaction. Join on public job ID and generation. Group acknowledged attempts twice from a single snapshot. Preserve the existing nullable total, known subtotal and coverage conventions. Never infer zero for pre-change data or a truncated stream.
- Count actual OpenCode step finishes and tool events, not shell commands inside a tool. Cache fields are optional independently. Use explicit Claude usage counters only; leave event-derived measures unavailable when no stream exists.
- Validate the JSON document and then the typed response. Use a finite set of codes for syntax, status, schema and rejected values, never parser messages. A single terminal object and successful exit remain mandatory. No retries on parse failure.
- First exercise local subprocess fixtures. Then use an isolated, pinned controller and at most four Sol launches, including one direct request only if the existing provider supports a matching API credential and transport. Use the same configured endpoint, no redirects and no tools. Keep test inputs synthetic. Compare extraction, usage and caveats, not prices.

## Risks / Trade-offs

- Measurement may precede an uncertain exit commit. It never certifies success. An owner loss still requires reconciliation.
- Missing fields, invalid counters and overflow must not produce plausible undercounts. Mixed adapters can expose different coverage. Never store tool arguments, model text or reasoning as diagnostics.
- An isolated comparison cannot qualify session handling or production transport. A failed trial stays a failure.
