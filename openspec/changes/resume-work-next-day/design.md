## Context

Use the existing project-local queue and record APIs, one pinned binary and a separate ignored trial directory. Run two tool-denied Sol members in fresh sessions. Neither a provider transcript nor this chat should supply the answer context.

## Goals / Non-Goals

**Goals:** Resolve a normal content question while stopped, then verify the completed result includes an earlier fact, the current decision and its reason, and the newly supplied answer. Confirm no replay using generations and the event cursor.

**Non-goals:** A simulated clock, unattended approval of real actions or a new product feature.

## Decisions

Day one: store a short onboarding brief in a thread. Have an analyst choose a check and record why. Give an editor a dependent task in that thread with a required audience clarification. After the question, stop and remove the disposable worker home. Keep only the pinned executable, team definition and project state for the next day.

Day two: use a fresh CLI client to inspect state, decision records, thread, pending question, prior attempts and the last event sequence. The trial operator selects the first offered audience, answering the question only. Start once, inspect the result and stop. Check that the first assignment was not rerun and only one additional launch occurred. Use an external one-time reminder; the product need not stay running overnight.

## Risks / Trade-offs

Stop if the selected project, executable or team differs, a gate replaces the expected question, or a worker is uncertain. No retries on a missing or ambiguous receipt. Use only the authorized route with one slot and at most three launches total. No provider credentials or raw transcripts are retained overnight. If the machine is unavailable, record the actual resume date.
