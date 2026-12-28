## Context

Preserve the headless CLI and the active overnight trial. The approved hybrid design uses compact lists, expressive details and consistent state labels. Database existence must not be a second configuration requirement.

## Goals / Non-Goals

**Goals:** Validate first use, make output readable on narrow and wide terminals, keep machine clients stable and avoid losing operational detail.

**Non-goals:** A TUI, new execution policy, project creation outside `init`, changing caller authority, schema conversion or publishing a release.

## Decisions

1. Discover the nearest marker and validate it before first use. Present a transient empty schema for missing-state reads. Stage the schema and first database mutation together and publish without overwriting an existing file. If another client wins, apply the database-only operation to its queue. Explicit `init` and `start` may create an empty queue. Preserve validation of pre-existing databases, lock ordering and inspection of existing state after bad edits. A live subscription must see later first writes.
2. Keep the existing structured responses. A single terminal layer owns width, emphasis, state names, wrapping, lists, blocks, diagnostics and hints. Keep JSON, NDJSON and the member protocol free of presentation. Use terminal colors only on a capable stream with no `NO_COLOR`. Redirected output is plain. Use Unicode cell width, stacked rows on narrow displays and never truncate user content in details.
3. Use current state rather than inferred success. Status highlights work and exceptions. Show task lineage, linked decisions, correlated replies and pending questions. Expose identifiers required for action. Move paths and operational metadata to details or `--verbose`.

## Risks / Trade-offs

Do not treat an unreadable or incompatible database as absent. Preserve shutdown if configuration breaks. Avoid reporting a failed command after a committed action just because supplementary information was unavailable. Formatting must not leak secrets or emit controls from data. Verify with a frozen controller, a separate candidate, fixture workers and pseudo-terminals.
