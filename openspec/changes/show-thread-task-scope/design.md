## Context

`conversation::send` resolves a task and `post` stores its ID in `posts.scope` along with the revision. The operator thread query omits scope. The shared message decoder also serves replies and member history, where the revision filter matters.

## Goals / Non-Goals

**Goals:** Identify the target on the message line in a single verbose discussion read, even without deliveries.

**Non-Goals:** Determine which revision saw the message, change who sees it, or change any action, permission or machine contract.

## Decisions

- Project nullable scope from the same ordered post rows in the existing operator read transaction. Use a short task label only for a recorded ID. Neither origin nor reply links establish scope. Log correlation is a viable fallback but requires a second read and a manual match.
- Gate the extra data on human verbose output at the operator read boundary. The CLI can emit the snapshot directly as JSON, so hiding a new field in the renderer alone is insufficient. Keep the shared decoder's other consumers intact.
- No writes, migration or new crash window. Repeating an interrupted inspection reads a fresh snapshot without dispatching work.

## Risks / Trade-offs

- Historical note mistaken for current acceptance → document the original-target meaning and preserve separate delivery indicators.
- Spurious association or changed JSON → test swapped targets, ordinary posts, addressed posts and JSON with verbosity enabled. Fall back to the checklist if accurate attribution requires more authority or history changes.
