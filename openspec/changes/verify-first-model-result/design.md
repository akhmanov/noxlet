## Context

The starter queue works offline. Starting it after the optional group exercise could also run unrelated assignments. A first-use check needs exactly one task with a verifiable answer, and a clear point at which to stop.

## Goals / Non-Goals

**Goals:** Verify one queued assignment, operator trust, model selection, isolated worker setup, progress, result inspection and shutdown. Show how a failed startup differs from a failed attempt.

**Non-goals:** A new wait command, automatic provider login, a release installer or live execution of pending examples.

## Decisions

Use the existing one-slot queue and an explicit dependency: developer writes the documentation in a disposable copy, tester reads the original and the candidate independently. Provide a pinned binary and a deterministic slow fixture. The sample project uses clean operator state separate from the team controller. Test the final instructions with an authorized Sol assignment, using only the selected provider in the worker home.

## Risks / Trade-offs

Starting supervision admits all eligible work. Use an empty disposable project or only the first task from the offline walkthrough. Never infer completion from readiness, print authentication data, run real providers in nested tests or silently retry ambiguous work. Preserve normal operator controls and document recovery.
