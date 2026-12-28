## Context

One canonical root already owns a supervisor and SQLite state. Use that boundary instead of a registry. Project files describe the team; the operator selects a trusted root and executable. Existing TOML projects must retain their current execution semantics.

## Goals / Non-Goals

Provide a YAML-first path for a single team, with an implicit coordinator, named members, role-level model, instructions and session defaults, a simple ordered workflow, and durable goal decisions. Preserve direct operator assignment. No cross-project pooling, Git automation for YAML teams, external credentials in YAML or automatic model fallback.

## Decisions

- Discover the nearest `noxlet.yaml` or legacy `noxlet.toml`, reject ambiguous roots. Explicit YAML initialization and a working example let users opt in without rewriting older projects. Resolve and validate role references before creating state. Project-defined work is tool-denied unless the operator explicitly authorizes project tools. Reuse the current workflow snapshot for agent identity and output handoff.
- Schedule one internal lead per YAML project by default. Keep the existing lead round fence and protocol. Offer only declared members and pin the selected agent in the same transaction as dispatch. Model overrides from the operator win. Bind session reuse to project-local identity, instructions, model, permissions and task scope. Do not share independent gate sessions or concurrently drive one persistent session.
- Build goal plans with the existing graph internally; surface goals rather than requiring users to manage a second grouping. Hold proposed work and reported results for operator decisions as configured. Store progress durably, and never close a continuous goal on one successful assessment.

## Risks / Trade-offs

An old client cannot interpret team snapshots. Fence writes with a schema version. Explicit decisions and a bounded plan avoid self-authorizing execution. No silent retries after ambiguous effects. Role settings are not permission grants.
