## Context

The checkout is itself a configured project. The starter example should create a separate two-member project, not add work to the checkout's team.

## Goals / Non-Goals

**Goals:** Verify the documented offline sequence using a built binary, no global command, fresh state and a clean directory. Distinguish submitting a task from running it.

**Non-goals:** A package installer, provider onboarding or changes to the runtime.

## Decisions

Use the repository tester directly for this self-contained check. Pin the controller separately from the sample. Give the tester a copy of the README and built executable, not a prepared shell alias. Run the operator sequence independently and compare IDs, membership, queue state and active workers. Use a separate state directory and check that the checkout stays untouched.

## Risks / Trade-offs

The tester inherits an internal caller context. Run the nested operator CLI with a clean environment in a separate disposable project. The tester may inspect the walkthrough but must not start a sample worker. Do not equate this local macOS check with a clean installation on all platforms.
