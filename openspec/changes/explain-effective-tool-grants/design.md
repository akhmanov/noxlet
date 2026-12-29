## Context

`grant` checks an explicit project path before saved trust. `tools_enabled` applies the profile override. Startup requires both gates, but diagnostics evaluated the second independently and the text assumed a persistent grant always wins.

## Goals / Non-Goals

Make the offline answer consistent with a noninteractive start in the same shell. No automatic trust, grant writes, login, probe or model invocation.

## Decisions

Reuse the current grant and profile checks rather than inventing another permission source. Validate the profile even without trust. For an explicit path mismatch, explain the mismatch first; for `no-tools`, explain the override; for a matching explicit project, explain the one-launch tool opt-in. Prefer the normal saved-trust instruction only when no override masks it.

## Risks / Trade-offs

A stored grant can differ from the effective grant, and selecting a profile does not make the project trusted. Exercise both cases and compare to real admission with disposable local workers. Avoid displaying environment values or implying authentication has been checked.
