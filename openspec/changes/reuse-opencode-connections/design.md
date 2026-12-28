## Context

OpenCode 2.5.1 lists available models with `models --standalone` and supports provider-targeted `auth export` / `auth import` via stdin. A model listing is not proof of sign-in. Sharing personal HOME or a shared server would also expose unrelated sessions and plugins.

## Goals / Non-Goals

Make a single user-selected provider and fallback reusable in new projects without inheriting the user's shell, tools, projects or sessions. Keep interactive project-only setup and automation available. No live sync or new authentication backend.

## Decisions

Use a private OpenCode home for an explicitly authorized user connection. OpenCode handles the credentials. Transfer only the chosen provider via bounded subprocesses; never log auth output or write a credential export file. Import only supported custom endpoint and model metadata from user configuration. Run discovery outside the project. Publish a user choice atomically after successful setup; allow clearing it. A model-only default requires no credentials.

After trust, initialize a distinct project worker home from that connection, keyed by connection generation. Bind the executable and native session scope to the chosen connection. Keep project-local login and user setup independent. Prefer environment, saved project fallback and explicit member routes over user defaults. No project configuration can request a personal auth export.

## Risks / Trade-offs

An imported login is a snapshot. Rotation requires a new setup; clearing the default does not revoke already issued credentials. Never silently replace a local login or grant trust. A failed transfer must not publish incomplete settings or start a worker. Use file permissions and a private staging directory, not project-local state, for user authority.
