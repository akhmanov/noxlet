## Why

Operators repeat model choice, custom provider configuration and sign-in for each project despite an existing OpenCode connection. A new trusted project should be able to answer using an explicitly selected user default.

## What Changes

- Let interactive setup select an available OpenCode model, copy only its provider connection with consent, configure a separate login or skip.
- Store a user fallback outside the checkout. Preserve per-project trust, isolated worker sessions, project settings and member overrides. Expose the source and a way to forget the default.

## Capabilities

### New Capabilities
- `operator-connections`: user model selection and optional scoped OpenCode connection reuse.

### Modified Capabilities

None archived.

## Impact

Setup, doctor, team resolution, authorized OpenCode worker startup and CLI guidance. No new provider client or queue schema.
